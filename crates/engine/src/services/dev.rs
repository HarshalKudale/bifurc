//! `devservice.*`: dev servers the engine runs for the CLI. A definition is a file in the workspace
//! (`devservices/<name>.json`: `{name, cmd, port?, cwd?, vault?, env?}`); a started service is a process tree the
//! engine supervises, with the last lines of its output in memory. Processes end with the engine (Windows: the
//! job object; unix: the process group, when the runtime drops its tasks). Which services run is written down
//! (`dev-services.json` beside `app.json`, names only, never secrets), so the next engine starts them again
//! after a restart; a service that is stopped, removed or exits on its own is no longer written down.

use std::{
    collections::{HashMap, VecDeque},
    path::PathBuf,
    process::Stdio,
    sync::{
        Arc, LazyLock, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, AsyncRead, BufReader},
    sync::oneshot,
};

use super::discovery::{descendants, discover_services, process_pairs};
use crate::{
    kernel::{CommandContext, CommandRegistry, bus},
    mcp::client::shell_command,
    protocol::{EngineError, Result},
    utils::{
        id::now_ms,
        json::{read_json, str_of, write_json_pretty},
        process::hidden_command,
    },
    workspace::{
        contracts::plain,
        fs::ws_dir,
        git_store::{CommitMutation, commit_mutation},
    },
};

const DIR: &str = "devservices";
/// Lines kept per service, and the longest one kept whole.
const RING: usize = 5000;
const LINE_CHARS: usize = 2000;

struct Line {
    ts: i64,
    stream: &'static str,
    text: String,
}

/// One run of a service. `code` is the exit code once `running` is false.
struct Run {
    pid: u32,
    started: i64,
    ended: i64,
    stopping: bool,
    running: bool,
    code: i32,
    lines: VecDeque<Line>,
    /// Lines pushed since the flusher last announced them.
    outbox: Vec<Value>,
    stop: Option<oneshot::Sender<()>>,
    /// The port the process tree opened, once found for a service that has a mapping.
    bound: Option<u16>,
}

type Shared = Arc<Mutex<Run>>;

impl Run {
    fn new(pid: u32, stop: oneshot::Sender<()>) -> Self {
        Self {
            pid,
            started: now_ms(),
            ended: 0,
            stopping: false,
            running: true,
            code: 0,
            lines: VecDeque::new(),
            outbox: Vec::new(),
            stop: Some(stop),
            bound: None,
        }
    }
}

/// The latest run of each service, by workspace and name.
static RUNS: LazyLock<Mutex<HashMap<(String, String), Shared>>> = LazyLock::new(Default::default);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Set once the engine is stopping: a process that ends after this ends with the engine, and stays written down.
static ENGINE_STOPPING: AtomicBool = AtomicBool::new(false);
/// Held while the list of running services is read and written.
static KEEPING: Mutex<()> = Mutex::new(());

/// Where the running services are written down, so the engine starts them again after a restart.
fn kept_file() -> PathBuf {
    crate::workspace::paths::data_dir().join("dev-services.json")
}

/// The services written down as running: `(workspace, name)`.
fn kept() -> Vec<(String, String)> {
    read_json(&kept_file())
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .map(|s| (str_of(s, "workspaceId").to_string(), str_of(s, "name").to_string()))
        .filter(|(w, n)| !w.is_empty() && !n.is_empty())
        .collect()
}

/// Write down (or cross out) one service as running.
fn keep(workspace: &str, name: &str, running: bool) {
    let _guard = lock(&KEEPING);
    let mut list = kept();
    let before = list.len();
    list.retain(|(w, n)| !(w == workspace && n == name));
    if running {
        list.push((workspace.to_string(), name.to_string()));
    } else if list.len() == before {
        return;
    }
    let file = kept_file();
    let _ = if list.is_empty() {
        std::fs::remove_file(file)
    } else {
        let rows: Vec<Value> = list.iter().map(|(w, n)| json!({ "workspaceId": w, "name": n })).collect();
        std::fs::write(file, Value::from(rows).to_string())
    };
}

/// Called when the engine starts to stop: the services still running stay written down for the next engine.
fn engine_stopping() {
    ENGINE_STOPPING.store(true, Ordering::SeqCst);
}

/// End every service the engine runs, as the engine stops, and wait for them (a few seconds at most): a process
/// left behind would hold its port, and with nobody reading its output it soon stops answering. They stay written
/// down, so the next engine starts them again.
pub async fn stop_all() {
    engine_stopping();
    let runs: Vec<Shared> = lock(&RUNS).values().cloned().collect();
    for run in &runs {
        let sender = {
            let mut run = lock(run);
            run.stopping = true;
            run.stop.take()
        };
        if let Some(sender) = sender {
            let _ = sender.send(());
        }
    }
    for _ in 0..200 {
        if runs.iter().all(|run| !lock(run).running) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}

/// Start again the services that ran when the engine last stopped. One that cannot start (its definition or
/// workspace gone, its port held, its vault sealed) is crossed out; what happened to each is returned as a line
/// for the log. A port still held by the engine that is going away is waited for a few seconds.
pub async fn restore(registry: Arc<CommandRegistry>) -> Vec<String> {
    let mut notes = Vec::new();
    for (workspace, name) in kept() {
        let params = json!({ "workspaceId": workspace, "name": name });
        let mut outcome = start(&params, &registry).await;
        for _ in 0..20 {
            match &outcome {
                Err(err) if err.message.starts_with("Port ") => {
                    tokio::time::sleep(Duration::from_millis(250)).await;
                    outcome = start(&params, &registry).await;
                }
                _ => break,
            }
        }
        match outcome {
            Ok(service) => {
                announce(&workspace, &name, service);
                notes.push(format!("dev server \"{name}\" restarted"));
            }
            Err(err) => {
                keep(&workspace, &name, false);
                notes.push(format!("dev server \"{name}\" not restarted: {}", err.message));
            }
        }
    }
    notes
}

fn dir_of(params: &Value) -> Result<PathBuf> {
    let ws = str_of(params, "workspaceId");
    if !plain(ws) || !ws_dir(ws).is_dir() {
        return Err(EngineError::not_found(format!("No workspace \"{ws}\".")));
    }
    Ok(ws_dir(ws).join(DIR))
}

fn definition(params: &Value) -> Result<Value> {
    let name = str_of(params, "name");
    let dir = dir_of(params)?;
    if !plain(name) {
        return Err(EngineError::not_found(format!("No service \"{name}\".")));
    }
    read_json(&dir.join(format!("{name}.json")))
        .filter(Value::is_object)
        .ok_or_else(|| EngineError::not_found(format!("No service \"{name}\".")))
}

fn run_of(params: &Value) -> Option<Shared> {
    lock(&RUNS).get(&(str_of(params, "workspaceId").to_string(), str_of(params, "name").to_string())).cloned()
}

/// What follows an escape character, taken out of `chars`: a sequence for the terminal, not for a reader.
fn skip_escape(chars: &mut std::iter::Peekable<std::str::Chars>) {
    match chars.next() {
        // Colours and cursor moves end at a byte from `@` to `~`.
        Some('[') => {
            for c in chars.by_ref() {
                if ('\u{40}'..='\u{7e}').contains(&c) {
                    break;
                }
            }
        }
        // A title, a link or other text for the terminal ends at BEL or at an escape and a backslash.
        Some(']' | 'P' | 'X' | '^' | '_') => {
            while let Some(c) = chars.next() {
                if c == '\u{7}' || (c == '\u{1b}' && chars.next_if_eq(&'\\').is_some()) {
                    break;
                }
            }
        }
        // Choosing a character set is an escape, a middle byte and the choice.
        Some('\u{20}'..='\u{2f}') => {
            while chars.next_if(|c| ('\u{20}'..='\u{2f}').contains(c)).is_some() {}
            chars.next();
        }
        _ => {}
    }
}

/// `text` as a person reads it: without colour or cursor sequences or other control characters, and with a line
/// a carriage return overwrote (a progress bar) down to its last state.
fn readable(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\u{1b}' => skip_escape(&mut chars),
            '\r' if chars.peek().is_some() => out.clear(),
            '\t' => out.push(c),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

fn push(run: &Shared, stream: &'static str, text: String) {
    let mut text = readable(&text);
    text.truncate(text.char_indices().nth(LINE_CHARS).map_or(text.len(), |(i, _)| i));
    let mut run = lock(run);
    if run.lines.len() == RING {
        run.lines.pop_front();
    }
    let ts = now_ms();
    run.outbox.push(json!({ "ts": ts, "stream": stream, "text": text }));
    run.lines.push_back(Line { ts, stream, text });
}

/// Tell clients a service changed; `service` is what `devservice.list` shows for it, null once removed.
fn announce(workspace: &str, name: &str, service: Value) {
    bus().emit("devservice.changed", json!({ "workspaceId": workspace, "name": name, "service": service }));
}

/// Announce the run's new lines as `event` (with `scope` merged in) at most every 250 ms, in push order, until it
/// ends and one more tick has passed (the log tail may still push once after the run stops).
fn flush(event: &'static str, scope: Value, run: Shared) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(250)).await;
            let ended = !lock(&run).running;
            if ended {
                tokio::time::sleep(Duration::from_millis(250)).await;
            }
            let lines = std::mem::take(&mut lock(&run).outbox);
            if !lines.is_empty() {
                let mut payload = scope.clone();
                payload["lines"] = json!(lines);
                bus().emit(event, payload);
            }
            if ended {
                break;
            }
        }
    });
}

/// Read `stream` line by line into the run's ring until it closes.
fn pump(
    stream: impl AsyncRead + Unpin + Send + 'static,
    name: &'static str,
    run: Shared,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let (mut reader, mut buf) = (BufReader::new(stream), Vec::new());
        loop {
            buf.clear();
            match reader.read_until(b'\n', &mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(_) => push(&run, name, String::from_utf8_lossy(&buf).trim_end().to_string()),
            }
        }
    })
}

/// Follow the file at `path` into the run's ring (stream `file`) until the run ends: from its end at the start,
/// then the appends; a file that shrinks is read again from its start.
fn tail(path: String, run: Shared) {
    tokio::spawn(async move {
        use tokio::io::{AsyncReadExt, AsyncSeekExt};
        let mut pos = tokio::fs::metadata(&path).await.map_or(0, |m| m.len());
        let mut partial = Vec::new();
        loop {
            let running = lock(&run).running;
            let len = tokio::fs::metadata(&path).await.map_or(0, |m| m.len());
            if len < pos {
                (pos, partial) = (0, Vec::new());
            }
            if len > pos
                && let Ok(mut file) = tokio::fs::File::open(&path).await
                && file.seek(std::io::SeekFrom::Start(pos)).await.is_ok()
            {
                let mut chunk = Vec::new();
                if let Ok(read) = file.take(len - pos).read_to_end(&mut chunk).await {
                    pos += read as u64;
                    partial.extend_from_slice(&chunk);
                    while let Some(end) = partial.iter().position(|b| *b == b'\n') {
                        let line: Vec<u8> = partial.drain(..=end).collect();
                        push(&run, "file", String::from_utf8_lossy(&line).trim_end().to_string());
                    }
                }
            }
            if !running {
                break;
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    });
}

/// The lines of `lines` to show for a search: `(index, is_match)`, ascending. A match has a needle
/// (case-insensitive) and a timestamp inside `[since, until]`; `context` lines on each side come along.
fn select(lines: &[Line], needles: &[String], context: usize, since: i64, until: i64) -> Vec<(usize, bool)> {
    let hit = |l: &Line| {
        let text = l.text.to_lowercase();
        l.ts >= since && l.ts <= until && needles.iter().any(|n| text.contains(n))
    };
    let hits: Vec<usize> = (0..lines.len()).filter(|i| hit(&lines[*i])).collect();
    let mut shown = Vec::new();
    for i in 0..lines.len() {
        if hits.iter().any(|h| h.abs_diff(i) <= context) {
            shown.push((i, hits.binary_search(&i).is_ok()));
        }
    }
    shown
}

async fn listening(port: u64) -> bool {
    let connect = tokio::net::TcpStream::connect(("127.0.0.1", port as u16));
    matches!(tokio::time::timeout(Duration::from_millis(300), connect).await, Ok(Ok(_)))
}

/// A definition with how its latest run is going.
async fn describe(def: &Value, run: Option<Shared>) -> Value {
    let mut out = def.clone();
    let (state, extra) = match run {
        None => ("stopped", json!({})),
        Some(run) => {
            let run = lock(&run);
            let state = if run.running {
                "running"
            } else if run.stopping || run.code == 0 {
                "stopped"
            } else {
                "crashed"
            };
            let extra = json!({ "pid": run.pid, "startedAt": run.started, "endedAt": (!run.running).then_some(run.ended),
                                "exitCode": (!run.running).then_some(run.code), "mappedPort": run.bound });
            (state, extra)
        }
    };
    out["state"] = json!(state);
    out.as_object_mut().expect("object").extend(extra.as_object().cloned().unwrap_or_default());
    if let (Some(port), "running") = (def["port"].as_u64(), state) {
        out["listening"] = json!(listening(port).await);
    }
    out
}

fn definitions(dir: &PathBuf) -> Vec<Value> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    files.iter().filter_map(|p| read_json(p)).filter(Value::is_object).collect()
}

async fn commit(params: &Value, action: &str, name: &str) {
    // Best effort: a workspace without a repository keeps the files and has no audit entry.
    let rel = format!("{DIR}/{name}.json");
    let _ = commit_mutation(CommitMutation {
        action,
        entity: "devservice",
        entity_id: name,
        entity_name: name,
        workspace_id: str_of(params, "workspaceId"),
        rel_path: &rel,
        actor: None,
        changed_fields: &[],
    })
    .await;
}

/// `<label>` or `<label>.localhost`, as a mapping names its domain.
fn mapping_domain(mapping: &str) -> String {
    let domain = mapping.trim().to_lowercase();
    if domain.ends_with(".localhost") { domain } else { format!("{domain}.localhost") }
}

/// Point the mapping `domain` of the workspace at `localhost:port`, making the mapping when there is none.
async fn point_mapping(registry: &Arc<CommandRegistry>, workspace: &str, domain: &str, port: u16) -> Result<()> {
    let ctx = CommandContext::internal(registry.clone());
    let target = format!("localhost:{port}");
    let listed = registry.invoke("entity.list", json!({ "workspaceId": workspace, "kind": "mappings" }), ctx.clone());
    let found = listed.await?["entities"]
        .as_array()
        .and_then(|all| all.iter().find(|m| str_of(m, "domain").trim().eq_ignore_ascii_case(domain)).cloned());
    match found {
        Some(mut mapping) => {
            if mapping["target"] != json!(target) {
                mapping["target"] = json!(target);
                registry.invoke("entity.update", json!({ "kind": "mappings", "entity": mapping }), ctx).await?;
            }
        }
        None => {
            let entity = json!({ "domain": domain, "target": target, "enabled": true });
            let made = json!({ "kind": "mappings", "workspaceId": workspace, "entity": entity });
            registry.invoke("entity.create", made, ctx).await?;
        }
    }
    Ok(())
}

/// How long after the start the process tree is looked at for the port it opens.
const BIND_WINDOW: Duration = Duration::from_secs(180);

/// Wait for the processes of `run` to listen on a port (the one the definition names when it is among them, else
/// the lowest) and point the service's mapping at it. Ends with the run.
fn bind_mapping(registry: Arc<CommandRegistry>, workspace: String, name: String, def: Value, run: Shared) {
    let Some(domain) = def["mapping"].as_str().filter(|m| !m.is_empty()).map(mapping_domain) else { return };
    tokio::spawn(async move {
        let began = std::time::Instant::now();
        while lock(&run).running && began.elapsed() < BIND_WINDOW {
            tokio::time::sleep(Duration::from_millis(1500)).await;
            let pid = lock(&run).pid;
            let tree = descendants(&process_pairs().await, pid);
            let mut ports: Vec<u16> =
                discover_services().await.into_iter().filter(|s| tree.contains(&s.pid)).map(|s| s.port).collect();
            ports.sort_unstable();
            let declared = def["port"].as_u64().and_then(|p| u16::try_from(p).ok());
            let Some(port) = declared.filter(|p| ports.contains(p)).or(ports.first().copied()) else { continue };
            let note = match point_mapping(&registry, &workspace, &domain, port).await {
                Ok(()) => format!("[bifurc] {domain} now points at localhost:{port}"),
                Err(error) => format!("[bifurc] could not point {domain} at localhost:{port}: {}", error.message),
            };
            lock(&run).bound = Some(port);
            push(&run, "stdout", note);
            announce(&workspace, &name, describe(&def, Some(run)).await);
            return;
        }
    });
}

async fn start(params: &Value, registry: &Arc<CommandRegistry>) -> Result<Value> {
    let def = definition(params)?;
    if let Some(run) = run_of(params)
        && lock(&run).running
    {
        return Ok(describe(&def, Some(run)).await);
    }
    let cwd = def["cwd"].as_str().filter(|c| !c.is_empty());
    if let Some(cwd) = cwd.filter(|c| !std::path::Path::new(c).is_dir()) {
        return Err(EngineError::bad_request(format!("The directory \"{cwd}\" does not exist.")));
    }
    // A leftover process on the port would answer `--wait` in place of the one started here.
    if let Some(port) = def["port"].as_u64().filter(|p| *p > 0 && *p <= u16::MAX as u64)
        && let Some(holder) = discover_services().await.into_iter().find(|s| u64::from(s.port) == port)
    {
        return Err(EngineError::conflict(format!(
            "Port {port} is held by {} (pid {}) — bifurc port free {port} --kill",
            holder.process_name, holder.pid
        )));
    }
    let mut wrap = shell_command(str_of(&def, "cmd"));
    let command = wrap.command_mut();
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    // The vault's secrets come with the call (the CLI) or from the unsealed vault (the app, which is never given
    // secret values), and are never kept.
    for (key, value) in def["env"].as_object().into_iter().chain(params["secrets"].as_object()).flatten() {
        command.env(key, value.as_str().unwrap_or_default());
    }
    if let Some(vault) = def["vault"].as_str().filter(|v| !v.is_empty() && params["secrets"].is_null()) {
        for (key, value) in crate::vault::secrets_by_name(str_of(params, "workspaceId"), vault).await? {
            command.env(key, value);
        }
    }
    let mut child =
        wrap.spawn().map_err(|e| EngineError::upstream(format!("Cannot start \"{}\": {e}", str_of(&def, "cmd"))))?;
    let (stop, stopped) = oneshot::channel();
    let run: Shared = Arc::new(Mutex::new(Run::new(child.id().unwrap_or(0), stop)));
    let readers: Vec<_> = [
        child.stdout().take().map(|s| pump(s, "stdout", run.clone())),
        child.stderr().take().map(|s| pump(s, "stderr", run.clone())),
    ]
    .into_iter()
    .flatten()
    .collect();
    lock(&RUNS).insert((str_of(params, "workspaceId").to_string(), str_of(params, "name").to_string()), run.clone());
    keep(str_of(params, "workspaceId"), str_of(params, "name"), true);
    if let Some(path) = def["logFile"].as_str().filter(|p| !p.is_empty()) {
        tail(path.to_string(), run.clone());
    }
    let (workspace, name) = (str_of(params, "workspaceId").to_string(), str_of(params, "name").to_string());
    flush("devservice.output", json!({ "workspaceId": workspace, "name": name }), run.clone());
    bind_mapping(registry.clone(), workspace.clone(), name.clone(), def.clone(), run.clone());
    let watched = run.clone();
    let exited = def.clone();
    tokio::spawn(async move {
        let waited = tokio::select! { status = child.wait() => Some(status), _ = stopped => None };
        let status = match waited {
            Some(status) => status,
            None => {
                let _ = child.start_kill();
                child.wait().await
            }
        };
        // Let the readers take what is left of the output, but not wait for a grandchild that holds the pipe.
        let _ = tokio::time::timeout(Duration::from_millis(300), futures::future::join_all(readers)).await;
        {
            let mut run = lock(&watched);
            run.code = status.ok().and_then(|s| s.code()).unwrap_or(-1);
            (run.ended, run.running) = (now_ms(), false);
        }
        if !ENGINE_STOPPING.load(Ordering::SeqCst) {
            keep(&workspace, &name, false);
        }
        announce(&workspace, &name, describe(&exited, Some(watched)).await);
    });
    Ok(describe(&def, Some(run)).await)
}

async fn stop(params: &Value) -> Result<Value> {
    let def = definition(params)?;
    keep(str_of(params, "workspaceId"), str_of(params, "name"), false);
    let run = run_of(params);
    if let Some(run) = &run {
        let sender = {
            let mut run = lock(run);
            run.stopping = true;
            run.stop.take()
        };
        if let Some(sender) = sender {
            let _ = sender.send(());
            for _ in 0..200 {
                if !lock(run).running {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(25)).await;
            }
        }
    }
    Ok(describe(&def, run).await)
}

/// End a process and everything it started. One level of children on unix.
async fn kill_tree(pid: u32) {
    let pid = pid.to_string();
    if cfg!(windows) {
        let _ = hidden_command("taskkill").args(["/PID", &pid, "/T", "/F"]).output().await;
    } else {
        let _ = hidden_command("pkill").args(["-KILL", "-P", &pid]).output().await;
        let _ = hidden_command("kill").args(["-KILL", &pid]).output().await;
    }
}

pub fn register(registry: &mut CommandRegistry) {
    registry.register("devservice.define", |params, _| async move {
        let dir = dir_of(&params)?;
        let name = str_of(&params, "name");
        if !plain(name) {
            return Err(EngineError::bad_request(format!(
                "\"{name}\" is not a service name (letters, digits, - and _)."
            )));
        }
        if str_of(&params, "cmd").trim().is_empty() {
            return Err(EngineError::bad_request("A service needs a command."));
        }
        let mut def = json!({ "name": name, "cmd": str_of(&params, "cmd") });
        for key in ["port", "cwd", "vault", "env", "logFile"] {
            if !params[key].is_null() {
                def[key] = params[key].clone();
            }
        }
        if let Some(mapping) = params["mapping"].as_str().filter(|m| !m.trim().is_empty()) {
            let domain = mapping_domain(mapping);
            let label = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
            if !domain.trim_end_matches(".localhost").split('.').all(label) {
                return Err(EngineError::bad_request(format!(
                    "\"{mapping}\" is not a mapping name (letters, digits and -, such as api or api.localhost)."
                )));
            }
            def["mapping"] = json!(domain);
        }
        let file = dir.join(format!("{name}.json"));
        let existed = file.exists();
        std::fs::create_dir_all(&dir)?;
        write_json_pretty(&file, &def)?;
        commit(&params, if existed { "update" } else { "create" }, name).await;
        announce(str_of(&params, "workspaceId"), name, describe(&def, run_of(&params)).await);
        Ok(json!({ "service": def }))
    });

    registry.register("devservice.list", |params, _| async move {
        let mut services = Vec::new();
        for def in definitions(&dir_of(&params)?) {
            let key = (str_of(&params, "workspaceId").to_string(), str_of(&def, "name").to_string());
            let run = lock(&RUNS).get(&key).cloned();
            services.push(describe(&def, run).await);
        }
        Ok(json!({ "services": services }))
    });

    registry.register("devservice.remove", |params, _| async move {
        stop(&params).await?;
        let name = str_of(&params, "name");
        std::fs::remove_file(dir_of(&params)?.join(format!("{name}.json")))?;
        lock(&RUNS).remove(&(str_of(&params, "workspaceId").to_string(), name.to_string()));
        commit(&params, "delete", name).await;
        announce(str_of(&params, "workspaceId"), name, Value::Null);
        Ok(json!({ "removed": name }))
    });

    registry.register("devservice.up", |params, ctx| async move {
        let service = start(&params, &ctx.registry).await?;
        announce(str_of(&params, "workspaceId"), str_of(&params, "name"), service.clone());
        Ok(json!({ "service": service }))
    });
    registry.register("devservice.down", |params, _| async move {
        let service = stop(&params).await?;
        announce(str_of(&params, "workspaceId"), str_of(&params, "name"), service.clone());
        Ok(json!({ "service": service }))
    });

    registry.register("devservice.logs", |params, _| async move {
        definition(&params)?;
        let since = params["sinceTs"].as_i64().unwrap_or(0);
        let mut lines: Vec<Value> = run_of(&params)
            .iter()
            .flat_map(|run| {
                let run = lock(run);
                run.lines
                    .iter()
                    .filter(|l| l.ts >= since)
                    .map(|l| json!({ "ts": l.ts, "stream": l.stream, "text": l.text }))
                    .collect::<Vec<_>>()
            })
            .collect();
        if let Some(last) = params["last"].as_u64() {
            lines.drain(..lines.len().saturating_sub(last as usize));
        }
        Ok(json!({ "lines": lines }))
    });

    // shortcut: no index; the rings (5000 lines per service) are scanned per query, fine until they are much bigger.
    registry.register("devservice.grep", |params, _| async move {
        let ws = str_of(&params, "workspaceId").to_string();
        let lower = |key: &str| -> Vec<String> {
            params[key].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_lowercase).collect()
        };
        let (needles, probes) = (lower("needles"), lower("probes"));
        let context = params["context"].as_u64().unwrap_or(0) as usize;
        let (since, until) = (params["sinceTs"].as_i64().unwrap_or(0), params["untilTs"].as_i64().unwrap_or(i64::MAX));
        let named = params["name"].as_str().filter(|n| !n.is_empty());
        if named.is_some() {
            definition(&params)?;
        }
        let mut runs: Vec<(String, Shared)> = lock(&RUNS)
            .iter()
            .filter(|((w, n), _)| *w == ws && named.is_none_or(|name| name == n))
            .map(|((_, n), run)| (n.clone(), run.clone()))
            .collect();
        runs.sort_by(|a, b| a.0.cmp(&b.0));
        let (mut out, mut probed) = (Vec::new(), false);
        for (service, run) in runs {
            let lines: Vec<Line> = lock(&run).lines.iter().map(|l| Line { ts: l.ts, stream: l.stream, text: l.text.clone() }).collect();
            probed |= lines.iter().any(|l| {
                let text = l.text.to_lowercase();
                probes.iter().any(|p| text.contains(p))
            });
            for (i, matched) in select(&lines, &needles, context, since, until) {
                let l = &lines[i];
                out.push(json!({ "service": service, "seq": i, "ts": l.ts, "stream": l.stream, "text": l.text, "match": matched }));
            }
        }
        Ok(json!({ "lines": out, "traced": probed }))
    });

    registry.register("devservice.freePort", |params, _| async move {
        let port = params["port"].as_u64().unwrap_or(0) as u16;
        let Some(holder) = discover_services().await.into_iter().find(|s| s.port == port) else {
            return Ok(json!({ "held": false, "port": port }));
        };
        let kill = params["kill"].as_bool().unwrap_or(false);
        if kill && holder.pid == std::process::id() {
            return Err(EngineError::bad_request("That port is the engine's own."));
        }
        if kill {
            kill_tree(holder.pid).await;
        }
        Ok(json!({ "held": true, "port": port, "pid": holder.pid, "processName": holder.process_name, "killed": kill }))
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{kernel::CommandContext, testing::scratch_data_root};

    async fn call(registry: &Arc<CommandRegistry>, name: &str, payload: Value) -> Result<Value> {
        registry.invoke(name, payload, CommandContext::internal(registry.clone())).await
    }

    #[tokio::test]
    async fn a_definition_round_trips_and_a_service_that_fails_is_crashed_with_its_output() {
        let _root = scratch_data_root();
        let mut registry = CommandRegistry::new();
        register(&mut registry);
        let registry = Arc::new(registry);
        let ws = json!("ws1");
        let define = json!({"workspaceId": ws, "name": "api", "cmd": "echo hello && exit 3", "env": {"A": "1"}});
        call(&registry, "devservice.define", define).await.unwrap();
        let listed = call(&registry, "devservice.list", json!({"workspaceId": ws})).await.unwrap();
        assert_eq!(listed["services"][0]["cmd"], "echo hello && exit 3");
        assert_eq!(listed["services"][0]["state"], "stopped");
        call(&registry, "devservice.up", json!({"workspaceId": ws, "name": "api"})).await.unwrap();
        for _ in 0..100 {
            let state = call(&registry, "devservice.list", json!({"workspaceId": ws})).await.unwrap();
            if state["services"][0]["state"] == "crashed" {
                assert_eq!(state["services"][0]["exitCode"], 3);
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let logs = call(&registry, "devservice.logs", json!({"workspaceId": ws, "name": "api"})).await.unwrap();
        assert_eq!(logs["lines"][0]["text"], "hello");
        assert_eq!(logs["lines"][0]["stream"], "stdout");
        let missing = call(&registry, "devservice.up", json!({"workspaceId": ws, "name": "nope"})).await;
        assert!(missing.is_err());
        let bad = json!({"workspaceId": ws, "name": "bad", "cmd": "x", "mapping": "my app"});
        assert!(call(&registry, "devservice.define", bad).await.is_err());
        call(&registry, "devservice.remove", json!({"workspaceId": ws, "name": "api"})).await.unwrap();
        let listed = call(&registry, "devservice.list", json!({"workspaceId": ws})).await.unwrap();
        assert!(listed["services"].as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_service_without_secrets_in_the_call_reads_its_unsealed_vault() {
        let root = scratch_data_root();
        let mut registry = CommandRegistry::new();
        register(&mut registry);
        crate::vault::register(&mut registry);
        let (registry, ws) = (Arc::new(registry), root.ws_id);
        let vault = call(
            &registry,
            "vault.create",
            json!({"workspaceId": ws, "name": "keys", "passphrase": "correct horse battery"}),
        )
        .await
        .unwrap();
        let id = vault["id"].clone();
        let secret = json!({"workspaceId": ws, "id": id, "name": "API_KEY", "value": "key-123456"});
        call(&registry, "vault.setSecret", secret).await.unwrap();
        let cmd = if cfg!(windows) { "echo %API_KEY%" } else { "echo $API_KEY" };
        let define = json!({"workspaceId": ws, "name": "vaulted", "cmd": cmd, "vault": "keys"});
        call(&registry, "devservice.define", define).await.unwrap();
        let named = json!({"workspaceId": ws, "name": "vaulted"});
        call(&registry, "devservice.up", named.clone()).await.unwrap();
        let mut text = Value::Null;
        for _ in 0..100 {
            text = call(&registry, "devservice.logs", named.clone()).await.unwrap()["lines"][0]["text"].clone();
            if !text.is_null() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert_eq!(text, "key-123456");
        // Sealed, the engine has no secrets to give and refuses to start it without them.
        call(&registry, "vault.seal", json!({"workspaceId": ws, "id": id})).await.unwrap();
        assert!(call(&registry, "devservice.up", named.clone()).await.is_err());
        call(&registry, "devservice.remove", named).await.unwrap();
    }

    #[tokio::test]
    async fn a_running_service_is_written_down_and_started_again_by_the_next_engine() {
        let _root = scratch_data_root();
        let mut registry = CommandRegistry::new();
        register(&mut registry);
        let registry = Arc::new(registry);
        let cmd = if cfg!(windows) { "ping -n 30 127.0.0.1 >nul" } else { "sleep 30" };
        let define = json!({"workspaceId": "ws1", "name": "keeper", "cmd": cmd});
        call(&registry, "devservice.define", define).await.unwrap();
        let named = json!({"workspaceId": "ws1", "name": "keeper"});
        let written = || kept().contains(&("ws1".to_string(), "keeper".to_string()));
        call(&registry, "devservice.up", named.clone()).await.unwrap();
        assert!(written(), "a started service is written down");
        call(&registry, "devservice.down", named.clone()).await.unwrap();
        assert!(!written(), "a stopped one is crossed out");
        // As the engine that went away left it: one service that can start again, one whose definition is gone.
        keep("ws1", "keeper", true);
        keep("ws1", "gone", true);
        let notes = restore(registry.clone()).await;
        assert!(notes.contains(&"dev server \"keeper\" restarted".to_string()), "{notes:?}");
        assert!(notes.iter().any(|n| n.starts_with("dev server \"gone\" not restarted")), "{notes:?}");
        let listed = call(&registry, "devservice.list", json!({"workspaceId": "ws1"})).await.unwrap();
        assert_eq!(listed["services"][0]["name"], "keeper");
        assert_eq!(listed["services"][0]["state"], "running");
        assert_eq!(kept(), vec![("ws1".to_string(), "keeper".to_string())]);
        call(&registry, "devservice.remove", named).await.unwrap();
        assert!(!kept_file().exists(), "nothing left to start again");
    }

    /// This test's events of `event`: the bus is global, so keep only those for `name` in `ws1`.
    fn collect(event: &str, name: &'static str) -> Arc<Mutex<Vec<Value>>> {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = seen.clone();
        bus().on(event, move |p| {
            if p["workspaceId"] == "ws1" && p["name"] == name {
                lock(&sink).push(p.clone());
            }
        });
        seen
    }

    async fn wait_for(what: impl Fn() -> bool) {
        for _ in 0..100 {
            if what() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    #[tokio::test]
    async fn define_up_down_remove_and_a_process_exiting_on_its_own_are_announced() {
        let _root = scratch_data_root();
        let mut registry = CommandRegistry::new();
        register(&mut registry);
        let registry = Arc::new(registry);
        let changed = collect("devservice.changed", "ann");
        let state = |at: usize| lock(&changed)[at]["service"]["state"].clone();
        let id = json!({"workspaceId": "ws1", "name": "ann"});
        call(&registry, "devservice.define", json!({"workspaceId": "ws1", "name": "ann", "cmd": "echo bye"}))
            .await
            .unwrap();
        assert_eq!((state(0), lock(&changed)[0]["service"]["cmd"].clone()), (json!("stopped"), json!("echo bye")));
        call(&registry, "devservice.up", id.clone()).await.unwrap();
        // The process ends by itself, which the watcher announces after `up` has.
        wait_for(|| lock(&changed).len() >= 3).await;
        assert_eq!(lock(&changed).len(), 3);
        assert_eq!(state(2), "stopped");
        assert_eq!(lock(&changed)[2]["service"]["exitCode"], 0);
        call(&registry, "devservice.down", id.clone()).await.unwrap();
        assert_eq!(lock(&changed).last().unwrap()["service"]["state"], "stopped");
        call(&registry, "devservice.remove", id).await.unwrap();
        assert!(lock(&changed).last().unwrap()["service"].is_null());
    }

    #[tokio::test]
    async fn a_failing_process_is_announced_as_crashed() {
        let _root = scratch_data_root();
        let mut registry = CommandRegistry::new();
        register(&mut registry);
        let registry = Arc::new(registry);
        let changed = collect("devservice.changed", "crash");
        call(&registry, "devservice.define", json!({"workspaceId": "ws1", "name": "crash", "cmd": "exit 3"}))
            .await
            .unwrap();
        call(&registry, "devservice.up", json!({"workspaceId": "ws1", "name": "crash"})).await.unwrap();
        wait_for(|| lock(&changed).iter().any(|p| p["service"]["state"] == "crashed")).await;
        let last = lock(&changed).last().unwrap().clone();
        assert_eq!(
            (last["service"]["state"].clone(), last["service"]["exitCode"].clone()),
            (json!("crashed"), json!(3))
        );
    }

    #[tokio::test]
    async fn output_is_announced_in_batches_in_order_and_complete() {
        let _root = scratch_data_root();
        let mut registry = CommandRegistry::new();
        register(&mut registry);
        let registry = Arc::new(registry);
        let output = collect("devservice.output", "out");
        let cmd = "echo one && echo two && echo three && echo four && echo five";
        call(&registry, "devservice.define", json!({"workspaceId": "ws1", "name": "out", "cmd": cmd})).await.unwrap();
        call(&registry, "devservice.up", json!({"workspaceId": "ws1", "name": "out"})).await.unwrap();
        tokio::time::sleep(Duration::from_millis(1000)).await;
        let batches = lock(&output).clone();
        let texts: Vec<&str> =
            batches.iter().flat_map(|b| b["lines"].as_array().unwrap()).map(|l| l["text"].as_str().unwrap()).collect();
        assert_eq!(texts, ["one", "two", "three", "four", "five"]);
        assert!(batches.len() < 5, "lines are batched");
        assert_eq!(batches[0]["lines"][0]["stream"], "stdout");
        assert!(batches[0]["lines"][0]["ts"].is_i64());
    }

    #[test]
    fn output_is_what_a_person_reads_without_the_terminal_sequences() {
        assert_eq!(readable("\u{1b}[1mbold\u{1b}[0m and \u{1b}[38;5;196mred\u{1b}[39m"), "bold and red");
        assert_eq!(
            readable("\u{1b}]0;a title\u{7}ready \u{1b}]8;;http://x\u{1b}\\link\u{1b}]8;;\u{1b}\\"),
            "ready link"
        );
        assert_eq!(readable("\u{1b}[2K\u{1b}[1Gcompiled\u{1b}(B ok\u{7}"), "compiled ok");
        assert_eq!(readable("10%\r55%\r100%"), "100%");
        assert_eq!(readable("tab\tand ünïcode — kept"), "tab\tand ünïcode — kept");
        assert_eq!(readable("cut\u{1b}"), "cut");
    }

    #[tokio::test]
    async fn colours_a_program_prints_do_not_reach_the_log() {
        let _root = scratch_data_root();
        let mut registry = CommandRegistry::new();
        register(&mut registry);
        let registry = Arc::new(registry);
        let cmd = if cfg!(windows) {
            "powershell -NoProfile -Command \"Write-Output ([char]27 + '[1;32mready' + [char]27 + '[0m on 3000')\""
        } else {
            "printf '\\033[1;32mready\\033[0m on 3000\\n'"
        };
        let named = json!({"workspaceId": "ws1", "name": "tint"});
        call(&registry, "devservice.define", json!({"workspaceId": "ws1", "name": "tint", "cmd": cmd})).await.unwrap();
        call(&registry, "devservice.up", named.clone()).await.unwrap();
        let mut text = Value::Null;
        for _ in 0..200 {
            text = call(&registry, "devservice.logs", named.clone()).await.unwrap()["lines"][0]["text"].clone();
            if !text.is_null() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert_eq!(text, "ready on 3000");
    }

    #[tokio::test]
    async fn a_mapping_is_made_when_missing_then_pointed_at_the_new_port() {
        let _root = scratch_data_root();
        let mut registry = CommandRegistry::new();
        crate::workspace::entities::register(&mut registry);
        let registry = Arc::new(registry);
        let mappings = || async {
            let ctx = CommandContext::internal(registry.clone());
            let listed = registry.invoke("entity.list", json!({"workspaceId": "ws1", "kind": "mappings"}), ctx).await;
            listed.unwrap()["entities"].as_array().unwrap().clone()
        };
        point_mapping(&registry, "ws1", "api.localhost", 3000).await.unwrap();
        let made = mappings().await;
        assert_eq!((made.len(), made[0]["target"].clone()), (1, json!("localhost:3000")));
        point_mapping(&registry, "ws1", "API.localhost", 3001).await.unwrap();
        let moved = mappings().await;
        let second = (moved.len(), moved[0]["target"].clone(), moved[0]["id"].clone());
        assert_eq!(second, (1, json!("localhost:3001"), made[0]["id"].clone()));
        assert_eq!(mapping_domain(" Api "), "api.localhost");
        assert_eq!(mapping_domain("api.localhost"), "api.localhost");
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn a_service_with_a_mapping_has_it_pointed_at_the_port_its_process_opens() {
        let _root = scratch_data_root();
        let mut registry = CommandRegistry::new();
        register(&mut registry);
        crate::workspace::entities::register(&mut registry);
        let registry = Arc::new(registry);
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let script =
            format!("$l=[Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,{port});$l.Start();Start-Sleep 120");
        let cmd = format!("powershell -NoProfile -Command \"{script}\"");
        let id = json!({"workspaceId": "ws1", "name": "bound"});
        let define = json!({"workspaceId": "ws1", "name": "bound", "cmd": cmd, "mapping": "bound"});
        let defined = call(&registry, "devservice.define", define).await.unwrap();
        assert_eq!(defined["service"]["mapping"], "bound.localhost");
        call(&registry, "devservice.up", id.clone()).await.unwrap();
        // Each look spawns two PowerShells, which on a busy runner can take most of a minute to find the port.
        let mut mapped = Value::Null;
        for _ in 0..900 {
            let listed = call(&registry, "devservice.list", json!({"workspaceId": "ws1"})).await.unwrap();
            mapped = listed["services"][0]["mappedPort"].clone();
            if !mapped.is_null() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        call(&registry, "devservice.down", id).await.unwrap();
        assert_eq!(mapped, json!(port));
        let listed = call(&registry, "entity.list", json!({"workspaceId": "ws1", "kind": "mappings"})).await.unwrap();
        assert_eq!(listed["entities"][0]["domain"], "bound.localhost");
        assert_eq!(listed["entities"][0]["target"], json!(format!("localhost:{port}")));
    }

    fn lines(texts: &[(i64, &str)]) -> Vec<Line> {
        texts.iter().map(|(ts, text)| Line { ts: *ts, stream: "stdout", text: text.to_string() }).collect()
    }

    #[test]
    fn select_returns_matches_with_context_and_honours_the_window() {
        let ring = lines(&[(1, "a"), (2, "b"), (3, "id=ABC"), (4, "c"), (5, "d"), (6, "e"), (7, "get /x"), (8, "f")]);
        let id = vec!["abc".to_string()];
        assert_eq!(select(&ring, &id, 0, 0, i64::MAX), [(2, true)]);
        assert_eq!(select(&ring, &id, 1, 0, i64::MAX), [(1, false), (2, true), (3, false)]);
        let path = vec!["/x".to_string()];
        assert_eq!(select(&ring, &path, 0, 6, 9), [(6, true)]);
        assert!(select(&ring, &path, 0, 0, 5).is_empty());
    }

    #[tokio::test]
    async fn a_log_file_is_followed_from_its_end_and_survives_truncation() {
        let _root = scratch_data_root();
        let file = std::env::temp_dir().join(format!("bifurc-tail-{}.log", now_ms()));
        std::fs::write(&file, "old line\n").unwrap();
        let run: Shared = Arc::new(Mutex::new(Run {
            pid: 0,
            started: 0,
            ended: 0,
            stopping: false,
            running: true,
            code: 0,
            lines: VecDeque::new(),
            outbox: Vec::new(),
            stop: None,
            bound: None,
        }));
        tail(file.display().to_string(), run.clone());
        tokio::time::sleep(Duration::from_millis(300)).await;
        std::fs::write(&file, "old line\nnew line\n").unwrap();
        tokio::time::sleep(Duration::from_millis(500)).await;
        std::fs::write(&file, "x\n").unwrap();
        tokio::time::sleep(Duration::from_millis(500)).await;
        lock(&run).running = false;
        let seen: Vec<String> = lock(&run).lines.iter().map(|l| format!("{}:{}", l.stream, l.text)).collect();
        assert_eq!(seen, ["file:new line", "file:x"]);
        let _ = std::fs::remove_file(&file);
    }
}
