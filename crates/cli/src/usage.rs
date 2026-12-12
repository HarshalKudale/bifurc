//! The text of `bifurc --help` and of each command group's `bifurc <group> --help`.

use crate::direct;

/// The short overview, printed for `--help`, `help` and no command, and appended to an unknown-command error.
pub const OVERVIEW: &str =
    "bifurc: curl for agents. Call an API with curl's own arguments; bifurc keeps cookies (per host:port) and
values between calls, prints one line per response, and --save names a call for a later session to repeat.
This page covers most work; one more option: bifurc help <word> (help csrf), bifurc <group> <verb> --help.

Set up once per server (saved calls use {{baseUrl}}; --env picks it; passwords stay in env, masked)
  bifurc env create dev && bifurc env set dev baseUrl=http://127.0.0.1:8080 email=a@b.co password=pw && bifurc env use dev

Call
  bifurc curl -X POST {{baseUrl}}/api/login -H 'Content-Type: application/json'
    -d '{\"email\":\"{{email}}\",\"password\":\"{{password}}\"}' --extract csrf=.csrfToken --save Login
  bifurc curl -X POST {{baseUrl}}/api/items -H 'X-CSRF-Token: {{csrf}}' -d '{\"name\":\"{{name}}\"}' --var name=x --save Add
  Output: 201 Created · 12ms · 40B json. --body prints the body, --select <jq> what jq picks,
  --expect-status 201 or --expect '.done == true' exit 1 when wrong. --extract name=<.path|header.x|cookie.x>
  keeps a value as {{name}} (--save: every send, per env); --session alice: her own jar, values.

Repeat (a later session starts here)
  bifurc status    (environments, base URLs, logins, saved requests, mock servers); requests show Add: what
    it sends and the line to send it. bifurc env auth dev --login Login after a 401/403
  bifurc requests send Add --env staging --var name=x --body · --each name=a,b,c · --pages page (to the end)

Stub an API the app needs
  bifurc mocks create '/api/items/:id' --method GET -d '{\"id\":\"{{path.id}}\"}' --name Item
  bifurc mocks serve --port 4010 --detach    (curl 127.0.0.1:4010/api/items/42 answers {\"id\":\"42\"})
  bifurc mocks update Item -d '{\"id\":\"{{path.id}}\",\"n\":1}'   (changes only what is given; mocks list)

Groups (help <group>): requests env mocks session cookies vars capture flows runner contract changes
  wait status agent setup workspaces mappings rules folders health services logs port mail webhooks faults
  record replay sync history export import vault account proxy settings tls engine update; all: help --all
Options: -w <workspace>  --session <name>  --json. Exit: 0 ok, 1 check failed, 2 usage, 3 not found,
  4 network, 5 no engine, 6 needs a person, 7 policy";

/// The full usage text, printed for `help --all`.
pub const USAGE: &str = "Usage: bifurc <group> <verb> [arguments] [options]
Looking for one option? bifurc help <word> prints the lines of every help that hold it.

Talks to the Bifurc engine that serves a data directory, over its socket (a named pipe on Windows).
The engine is found through <data-dir>/runtime.json. A command that needs the engine starts one in the
background if none is running; it keeps running with a tray icon after this terminal closes.

Everything the desktop app does once its first-run setup is done can be done here. Every group of saved
items has the same verbs: list, show, create, update, patch (set any field from JSON), duplicate, delete,
and enable|disable or the verb that runs it (send, run) where that applies. An item is named by its id or
by its name.

Groups (bifurc <group> --help shows the arguments and options of each verb)
  agent         init                                                  A cheat sheet of this CLI for AI agents, in the repo
  workspaces    list | show | create | update | use | sync | publish | import | delete
  env           list | show | use | create | set | unset | patch | duplicate | delete
  mappings      list | show | create | update | patch | enable | disable | duplicate | delete
                                                                      <sub>.localhost → target
  rules         list | show | create | update | patch | enable | disable | duplicate | delete
                                                                      Forward-proxy rules
  mocks         list | show | create | update | patch | enable | disable | scenario | status | hits | serve | duplicate | delete
                                                                      Mocked responses
  requests      list | show | create | update | patch | send | reflect | duplicate | delete
                                                                      REST, GraphQL, gRPC, SOAP, WebSocket, SSE, Socket.IO, MCP
  folders       list | create | rename | move | delete | confirm | restore
                                                                      Folders of the request, mock, flow and rule trees
  runner        run | status | cancel | config | configure             Run a folder's requests, a line each
  contract      check | update-mock | snapshot                        Compare mocks with what the real API answers
  flows         list | show | create | update | validate | run | loadtest | loadstatus | loadcancel | status | cancel | duplicate | delete
                                                                      Saved chains of requests
  health        list | show | create | update | run | delete          Health checks
  capture       list | show | diff | watch | pin | unpin | mock | request | secrets | import | remove | clear | pause | resume | cache
                                                                      Traffic the proxies captured
  cookies       list | set | clear | configure                       The cookie jar of the workspace's requests
  session       show | reset                                          Your named session: cookies, variables, environment
  changes       [--since <seq|time>] [--mine]                         What others changed since you last asked
  claim         [--release|--force] <request|mock|flow|env> <name>   Lock an item you are editing (30 minutes)
  claims                                                              The live claims
  vars          list | set | clear                                    The runtime variables of the session
  sync          status | changes | pull | push | commit | diff | discard | confirm | restore
                                                                      Git: what changed, and the remote
  history       log | file | show | export                            The audit log and a file's commits
  export        formats | create                                      A workspace's items as a file
  import        check | run                                           A file of Postman, Insomnia, OpenAPI, …
  vault [beta]  list | providers | create | set | unset | test | setup | approve | unseal | seal | rename | passphrase | delete | run
                                                                      Encrypted secrets
  account       list | login | repos | logout                         GitHub sign-in
  proxy         status | start | stop | restart                       The forward and the reverse proxy
  settings      show | update                                         Ports, HTTPS, telemetry
  tls           status | generate | export | importcert | importkey | remove
                                                                      The root certificate of HTTPS interception
  services      list | define | up | down | restart | remove | ps | show   Dev servers the engine runs; local ports
  logs          <service> [--errors] [--since 2m] [--grep x] [--last 50]   A dev server's output, filtered
  port          free <port> [--kill]                                  What holds a port, and stopping it
  mail          list | show | last | clear                            Mail the local SMTP sink caught; codes and links
  webhooks      listen | stop | list | show | save | trigger  Capture a webhook from the internet as a request
  jwt           decode | mint                                         Read a token's claims and expiry; sign a test token
  policy        show | check                                          Guardrails for agents: the workspace's policy.yaml
  approvals     list | approve | deny                                 Calls a policy holds for a person; decided at a terminal
  types         <request> [--lang ts|zod|python|go] [--out f]         Types inferred from a request's responses
  openapi       infer [--folder f] [--out f] [--title t]             OpenAPI 3 file from saved requests, mocks, captures
  faults        add <target> [--latency ms] [--status n] | list | clear Inject latency, errors, drops into proxy traffic
  record        start | stop | status | list                           Record proxied traffic of chosen hosts into a cassette
  replay        <cassette> [--passthrough] | stop | status              Serve a recorded cassette instead of the real hosts

Engine
  engine start [--transport socket|ws] [--no-tray]   Start a standalone engine in the background
  engine stop                            Stop it gracefully; the interfaces using it close too
  engine restart                         Stop it and start it again; the interfaces reconnect
  engine status                          Where it runs, without opening a session
  status                                 Engine, proxy, workspace, environment, mocks, capture and cookies in two lines
  wait <url|check> | --port <n> | --capture   Block until a URL answers, a port accepts, or a request is captured
  setup [--accept-terms --accept-privacy] [--workspace <name>]   First-run setup without the app (see: bifurc help setup)
  update [check | skip <version>]        Whether a newer Bifurc exists and how this install gets it; check asks now

Anything else
  curl <curl arguments> [--save <name>]  Run a curl command through the engine: shared cookie jar, environments, one summary line
  call <command> [<json-payload>]        Any engine command, e.g. call server.status
  commands                               List every engine command
  --mcp                                  First argument: serve these commands as tools for an AI agent (MCP, stdio)
  help [<group>]

Options
  --data-dir <path>    Default: the desktop app's data directory (or BIFURC_DATA_DIR)
  -w, --workspace <id|name>
                       The workspace to act on, by id or name (or BIFURC_WORKSPACE). Default: the active one, which the
                       desktop app shows. `bifurc status` says which workspace a command acts on, and why
  --session <name>     Work in a named session: its own cookie jar, runtime variables and environment (or
                       BIFURC_SESSION). Without one you share the desktop app's jar and selected environment
  --no-start           Fail instead of starting an engine when none is running
  --json               Machine-readable output
  -h, --help

Exit codes
  0 succeeded    1 ran, but a test, expectation, script or check failed (a flow or folder run with a failure,
                 a health check that does not answer)
  2 usage error (unknown command, verb or option; missing or bad argument; ambiguous name), or an update
    refused because another session changed the item since you showed it (--force overwrites)
  3 a named thing was not found    4 network error of what was sent (refused, DNS, timeout)
  5 the engine is not running and could not be started or reached
  6 needs a person: a sealed vault and no terminal to ask on, or a call the workspace policy holds for approval;
    vault run exits with the program's own code
  7 blocked by the workspace policy (policy.yaml): `blocked by policy \"name\": METHOD url`; see: bifurc policy --help";

const AGENT: &str = "Usage: bifurc agent init [--dir <repo>] [--target agents|claude|both] [--skill]

Teaches an AI agent this CLI in one read: a short cheat sheet, then the names in the workspace (environments,
request folders, flows), written between <!-- bifurc:begin --> and <!-- bifurc:end -->. Run it again to refresh
the block in place; the rest of the file is not touched.

  init                 Write the block into the repo's AGENTS.md and/or CLAUDE.md
  --dir <repo>         The repo (default: the current directory)
  --target <files>     agents, claude or both. Default: the one that exists, both when both do, AGENTS.md when none
  --skill              Also write .claude/skills/bifurc/SKILL.md (overwritten): the same sheet as a skill
With --no-start and no engine running, the workspace names are left out.";

const CURL: &str = "Usage: bifurc curl <curl arguments> [options]

curl's own arguments, run by the engine (its cookie jar, its environments), printing the summary line of
requests send. A leading `curl` word is ignored, and the whole command may be one quoted string.

  bifurc curl -X POST https://api.localhost/users -H 'Content-Type: application/json'
      -d '{\"email\":\"a@b.co\"}' --save \"Create user\" --folder auth   (all on one line)
  bifurc curl -s https://api.localhost/users/1 --select .email

curl options  -X -H -d/--data --data-raw --data-binary --data-ascii --data-urlencode --json -F --form-string
              -G -u -A -e -b --url --oauth2-bearer, -k (no certificate check), -L (follow redirects),
              -m/--max-time <seconds>. Accepted and ignored: -s -S -v --compressed --connect-timeout.
              -c/--cookie-jar <file> is ignored too: the engine's jar keeps the cookies. -d @file, --json @file
              and -F name=@file are read here. -i shows the headers, -I sends HEAD, -o <file> is --out,
              -f exits 1 on a status of 400 or more. Any other curl option is refused (exit 2).
Save          --save <name>     Save the request, then send the saved one
              --save-only       Save without sending
              --folder <path>   A folder of the request tree, e.g. auth/admin; missing ones are created
              --update          Replace the request of that name (its id, folder, scripts and tests stay)
              --no-templatize   Save as written. Otherwise a base URL, a credential or a value of the
                                environment becomes {{variable}}; a credential nobody holds becomes {{token}}
Output        --body --headers --select <path> --out <file> --max-body <bytes> --raw --quiet
              --expect-status <code> --expect '<path> <op> <value>'
              --bifurc-json     The machine-readable result (--json is curl's: data to send)
Run           --var KEY=VALUE   A variable for this run (repeatable)    --env <name>   Another environment
              --no-jar          Send without the workspace's cookie jar   --fresh-session   An empty throwaway jar
              --extract name=<path>   Keep a value of the response for later {{name}} (see: bifurc session --help);
                                      with --save, every send of the saved request keeps it, in the environment
                                      it is sent with (a post-script line; cookie.x and jq filters: this send only)";

const WAIT: &str = "Usage: bifurc wait <url|health check> [--status <code>] [--timeout 30s] [--interval 500ms]
       bifurc wait --port <n> [--host localhost] [--timeout 30s] [--interval 500ms]
       bifurc wait --capture [--method M] [--host H] [--path P*] [--status 4xx] [--origin real|mock|mapped|rule|error|server|webhook]
                   [--grep text] [--timeout 30s] [--interval 500ms]

Polls until the thing is ready, then prints one line (`ready · http://api.localhost/health 200 · 2.4s`) and
exits 0. After --timeout it exits 4 and says why the last attempt failed.
  <url>       Ready when the URL answers with any status, or with --status. A health check's name means its URL;
              {{variables}} are resolved. http:// is added to an address without a scheme.
  --port      Ready when a TCP connection is accepted. Needs no engine. localhost (the default) tries
              127.0.0.1 and [::1]; an IP --host tries only that address.
  --capture   Ready when a new request that matches the filters of capture list is captured.
Durations are 500ms, 30s, 2m or a number of seconds.";

const SETUP: &str =
    "Usage: bifurc setup [--accept-terms --accept-privacy] [--workspace <name>] [--port <n> --proxy-port <n>]

The app's first-run setup, for a machine that has no app (a container, CI). Every other command is refused
until it is done. Never run implicitly.
  (no flags)        Print the state and the URLs of the terms and the privacy policy; exit 0 when the setup is
                    finished, 6 when it is not.
  --accept-terms --accept-privacy
                    Record that YOU accept the terms of service and the privacy policy at the URLs it prints.
                    Both are required; with one, that one is recorded and the other is named (exit 6).
  --workspace       Name of the first workspace (default Default); made only when there is none.
  --port            Reverse proxy port (default 80)    --proxy-port   Forward proxy port (default 8080)
Order, as in the app: accept terms, accept privacy, start the proxies, create the workspace, complete.
Run again when finished, it only prints the state.";

const WORKSPACES: &str = "Usage: bifurc workspaces <verb>

  list
  show [<id|name>]                       The active workspace when none is named
  create <name> [--account <login>]      A new local workspace, made active; with --account that account owns it
  update <id|name> --name <new name>
  use <id|name>                          Make it the active workspace
  sync [--message <text>]                Sync everything that was never synced, one commit per item, then push
                                         when there is a remote; --message is the commit message (bifurc sync
                                         --help has the finer verbs)";

const ENV: &str = "Usage: bifurc env <verb>

Global is always applied; the selected environment overrides it; a lone extra environment is selected
without being asked for. Passwords and tokens are plain variables (env set dev password=…): every output
masks secret-looking names, show --reveal prints them. A vault is optional, for secrets a person unlocks.

  list
  show [<id|name>] [--reveal]            One environment over Global (default: the selected one); secret-looking
                                         names are masked
  use <id|name>
  set <id|name> <KEY=VALUE>...           Set variables of one environment (Global is named Global), adding
                                         the ones it does not have
  unset <id|name> <KEY>...               Remove variables of one environment
  auth <id|name> --login <request|flow> [--flow <name>] [--retry true|false] | --off
                                         Run that login once on a 401 or 403, then send again (`↻ re-authenticated`)";

const MAPPINGS: &str = "Usage: bifurc mappings <verb>

A mapping serves <sub>.localhost from a target (host:port or an http(s):// URL).

  list
  show <id|domain>
  create <sub|domain> <target> [--label <text>] [--disabled]
  update <id|domain> [--domain <sub|domain>] [--target <target>] [--label <text>]
  enable|disable <id|domain>";

const RULES: &str = "Usage: bifurc rules <verb>

A rule sends the forward proxy's requests whose URL matches a pattern to a mapping or to another server.

  list
  show <id|name>
  create <pattern> (--mapping <id|domain> | --target <url>) [--name <text>] [--regex] [--disabled]
  update <id|name> [--pattern <text>] [--regex | --no-regex] [--mapping <id|domain> | --target <url>]
                   [--name <text>]
  enable|disable <id|name>               Enabling a rule disables another enabled rule with the same pattern";

const MOCKS: &str = "Usage: bifurc mocks <verb>

A mock created here is the whole response: nothing is asked of the real server.

  list
  show <id|name>
  create <url-pattern> [--method GET] [--name <text>] [--status 200] [-H \"k: v\"]...
                       [-d, --data <text> | --body-file <f>] [--delay <ms>] [--regex] [--disabled]
  create --curl <command> [--name <text>] [--disabled]
                                         A mock of the call a cURL command makes, answering an empty 200
  create --from-request <request> [--name <text>] [--var k=v]... [--env <name>] [--disabled]
                                         Send the saved REST request once and mock the answer it got
  create --from-capture <entry> [--name <text>] [--disabled]
                                         Mock a captured exchange (same as: capture mock <entry>)
  update <id|name> [--url <pattern>] [--method <m>] [--name <text>] [--status <code>] [-H \"k: v\"]...
                   [-d, --data <text> | --body-file <f>] [--delay <ms>] [--regex | --no-regex]
                                         Only what is given changes; -H \"k:\" removes a header
  enable|disable <id|name>               Enabling a mock disables another enabled mock of the same call
  scenario <mock> [<scenario>] [--list] [--delay <ms>]
                                         Switch a call between its answers; no scenario (or --list) lists them
  status                                 A line per call: name, method, pattern, active scenario, on/off, hits
  hits <mock> [--last 5]                 Captured requests this call's mocks answered: did the app hit the mock?
  serve [--port 4010] [--host 127.0.0.1] [--fallthrough <base-url>] [--detach] [--quiet]
                                         The enabled mocks over plain HTTP on a local port (no proxy or
                                         certificate). --detach keeps it running under the engine, also after a
                                         restart, until `serve --stop`; without it, it blocks and prints a line
                                         per request. The host of a pattern is ignored (/orders matches
                                         http://api.localhost/orders). No match: 404 naming the closest mocks,
                                         or --fallthrough forwards upstream (a partial mock then answers only
                                         its mocked parts)
  serve --stop [--port N] | --status      Stop the mock server(s) / list the running ones

--method takes * for any method.

Patterns: /api/items/:id (or {id}) matches any id, * one segment, ** the rest; a pattern without ?query
matches any query. --regex is tried on the whole URL and on the path alone (^/api/x$ works); named groups
(?<id>...) are parameters. The answer can quote the request: {{path.id}} {{query.page}} {{header.x-y}}
{{body}} {{body.user.name}} {{method}} {{url}}, e.g.
  bifurc mocks create /api/notifications/:id/read --method POST -d '{\"id\":\"{{path.id}}\",\"read\":true}'

Scenarios: the mocks of one call (same method and URL pattern) are the answers of that call, one enabled.
The one named plainly is `default`; a scenario is named \"<default name> · <scenario>\" (Get orders · empty).
A scenario that does not exist and is a preset is created from the default mock, then switched on:
  error500 (500) | error401 (401) | notfound (404) | empty (200 [] or {}) | slow (default answer + --delay,
  3000 ms) | timeout (default answer + a 60000 ms delay, longer than common client timeouts)";

const REQUESTS: &str = "Usage: bifurc requests <verb>

Saved requests of every type: rest (the default), graphql, grpc, soap, websocket, sse, socketio, mcp.
A request is named by its id, its name, a unique start of its name (get -> Get order) or of its id (4+).

  list [--type <type>] [--folder <path>] [--grep <text>] [--ids]
                                         One line each: folder, method, URL, name
  show <name> [--curl] [--reveal]        Summary of a request; --curl prints it as a curl command (REST)
  create [--type <type>] --url <url> [--name <text>] [-H \"k: v\"]... <options of the type>
  create --curl <command> [--name <text>]   The request a cURL command describes, of the type it turns out to be
  update <id|name> [--type <type>] <the options of create>
                                         Only what is given changes; -H \"k:\" removes a header
  send <id|name> [--type <type>]         Send a saved request; the engine resolves it and runs its scripts
  send [--type <type>] --url <url> <the options of create>
                                         Send a request that is not saved
  --extract name=<path>                  After the send, keep the value at <path> of the JSON body, or `status`,
                                         `header.<name>` or `cookie.<name>` (a CSRF token), as the session's
                                         variable {{name}}; repeatable; exit 1 if it is absent
  --fresh-session                        Send (rest) with an empty throwaway cookie jar
  --var KEY=VALUE                        Send with this variable ({{KEY}}) over the environment's; repeatable
  --each <rows>                          Send a saved request once per row, a line each: key=v1,v2,… or a JSON
                                         array of variable objects or @file (--out page{{page}}.json per row)
  --pages page[=.nextPage]               Send a saved list request page after page: {{page}} starts at its --var
                                         (or 1) and takes the next page the answer names until there is none
  --env <id|name>                        Send with this environment instead of the selected one
  --data <text|@file>                    On a saved send: replaces its body (graphql: variables)
  --patch '<path>=<value>'               On a saved send: sets a field of its JSON body, e.g. '.qty=2'; repeatable
  reflect <address>                      Services and methods a gRPC server reports through reflection

Output of send (rest, graphql, soap, grpc): one line such as \"201 Created · 142ms · 4.2KB json · tests 3/3 ✓\";
a failure adds a reason line (\"✗ …\") and exits 1, and an error status shows up to 384 bytes of the body
  --body                                 The body, up to --max-body <bytes> (default 2048; 0 = all); text only
  --headers                              The response headers; secrets are masked (--reveal shows them on a terminal)
  --select <jq>                          What a jq filter picks from the JSON body, one value per line
                                         (.items[0].id, or full jq: '[.items[] | select(.done)] | length')
  --out <file>                           Save the whole body to a file
  --raw                                  Exactly the body bytes, nothing else
  --quiet                                Nothing printed; the exit code says it
  --expect-status <code>                 Exit 1 unless the status is this
  --expect '<path> <op> <value>'         Exit 1 unless it holds, e.g. 'status < 300' or '.items | length > 0'; repeatable;
                                         or a jq filter that must give true: 'all(.items[]; .id > 0)'
  --json                                 {schemaVersion, status, statusText, durationMs, size, contentType, tests, body, …}

Body of a rest request
  rest        [-X, --method GET] [-d, --data <text|@file> | --body-file <f>]
Other types (graphql, grpc, soap, websocket, sse, socketio, mcp) and their options: bifurc help request-types

--type is only needed to tell apart two requests of different types with the same name. send runs the
request's scripts and tests; they are written with patch, as is anything else create and update have no
option for (bifurc requests show <request> --json prints every field).";

const REQUEST_TYPES: &str = "Usage: bifurc requests create|update|send --type <type> <the options of the type>

Options of each type
  graphql     (--query <text> | --query-file <f>) [--variables <json>] [--operation <name>]
  grpc        --method <pkg.Service/Method> [-d, --data <json|@file> | --body-file <f>]
              [--proto <protoFileId> | --reflection]
              --url is the server address; -H is metadata; a client-streaming method takes a JSON array of
              messages; without --proto the method is found through reflection
  soap        [--action <SOAPAction>] [-d, --data <xml|@file> | --body-file <f>]
  websocket   send takes [-d, --data <message>] [--wait <seconds, default 2>]: it connects, sends the
              message, prints what was sent and received in that time, and disconnects
  sse         [-X, --method GET] [-d, --data <text|@file> | --body-file <f>]; send takes [--wait <seconds, default 5>]:
              it opens the stream, prints the events that arrive in that time (or until the server ends it),
              and closes it
  socketio    [--namespace </ns>] [--path </socket.io>] [--auth <json object>] [--listen <event>]...;
              only the events named with --listen are printed (every event when none is named); send takes
              [--event <name> [-d, --data <arguments>] [--ack]] [--wait <seconds, default 2>]: it connects,
              emits the event, prints what was emitted and received in that time, and disconnects. The
              arguments are a JSON array (one per element), any other JSON value or plain text (one argument);
              --ack asks the server to acknowledge the event
  mcp         [--transport stdio|http]; --url is the command that starts the server (stdio) or the address of
              its endpoint (http), and says which when --transport does not; -H is a header of an endpoint
              and an environment variable of a program. send connects and prints the tools, prompts and
              resources the server declares, or takes one of [--tool <name> [--arg <name=value>]...],
              [--prompt <name> [--arg <name=value>]...] and [--resource <uri>] and prints the answer, waiting
              [--wait <seconds, default 60>] for it; a value is read as the type the tool declares for it";

const HEALTH: &str = "Usage: bifurc health <verb>

A health check is a URL, with {{variables}}, that answers or does not.

  list
  show <id|name>
  create <name> <url> [--auto]           --auto: the desktop app re-checks it every 30 seconds
  update <id|name> [--name <text>] [--url <url>] [--auto | --no-auto]
  run [<id|name>]                        Check one, or all of them; exits 1 when one does not answer
  delete <id|name>";

const FLOWS: &str = "Usage: bifurc flows <verb>

A flow is a saved graph of nodes: each node's output is the next one's input. A straight line of requests
is written as steps (create --steps); any graph as JSON (create, update). validate prints `ok` or one line
per problem (exit 1); --json adds the ports of each node.

Steps (YAML or JSON), compiled into the graph; `flows show` prints a line flow back as steps
  name: Checkout happy path
  steps:
    - request: Login as admin        a saved request by name: exact, any case or a unique prefix
    - request: Create cart
      extract: { cartId: .id }       later steps can use {{cartId}} in the URL, headers and body
    - request: Add item
      vars: { qty: 2 }               variables for this step only
      expect: [ status == 201, .items | length == 1 ]   == != < <= > >= contains; a miss fails the run
                                     in [ ], quote one with an index: '.items[0].qty == 2'
    - inline: POST {{baseUrl}}/orders      a request made here, saved as <flow> · <n>; headers:, body:
    - mail: { to: \"{{email}}\", timeout: 30s, extract: { otp: otp } }   wait for mail in the local sink (bifurc
                                       mail); extract takes otp, link, subject, id; saved as an inline request

The JSON of a flow
  {\"name\": \"Login then list\", \"folderId\": \"<folder of the flow tree, optional>\",
   \"inputs\": [{\"name\": \"user\", \"value\": \"default\"}],
   \"settings\": {\"timeoutMs\": 60000, \"persistVariables\": false},
   \"nodes\": [{\"id\": \"start\", \"type\": \"start\", \"name\": \"\", \"x\": 60, \"y\": 120}, …],
   \"edges\": [{\"id\": \"e1\", \"from\": \"start\", \"port\": \"out\", \"to\": \"login\"}, …]}

  Every node has id, type, name and x, y (where the desktop app draws it). By type, with its output ports:
  start      (one per flow, where a run begins)                                          out
  request    requestKind, requestId: the saved request it sends (requestKind is the kind
             requests list --json shows: requests, graphqlRequests, grpcRequests,
             soapRequests, sseRequests, wsConnections, socketioRequests); executeScripts,
             executeTests (default true), ignoreTestErrors, failOnStatus (default true: a
             non-2xx answer leaves by error), retries, retryDelayMs                      success, error
  stream     requestKind, requestId of an sse, websocket, socketio or grpc request;
             message (what is sent), event (socketio), maxMessages, idleTimeoutMs,
             listenMs                                                                    message, closed, error
  mcp        requestKind mcpRequests, requestId; call: tool|prompt|resource; target: its
             name or URI; arguments: [{name, value}]                                     success, error
  mail       arguments: [{name, value}] with names to (an address or part of one), from,
             subject, body (a part of each, any case); empty or missing takes any.
             timeoutMs (default 30000). Waits for the newest matching mail of this run
             in the mail sink; output {id, subject, from, to, text, html, otp, link}      success, error
  condition  branches: [{id, name, match: all|any, rules: [{path, op, value}]}]          <branch id>…, else
  if         expression: JavaScript over input and vars                                  true, false
  validate   rules: [{path, op, value}]                                                  pass, error
  evaluate   expression: JavaScript over input and vars; its value is the output         out, error
  delay      delayMs                                                                     out
  or         (goes on when any one of its inputs arrives)                                out
  repeat     count                                                                       each, done
  forEach    path: the list in its input to go through                                   each, done
  data       value: any JSON, a constant                                                 out
  sample     value: any JSON, handed on as the output                                    out
  display    (shows its input in the desktop app)                                        out

  op is one of equals, notEquals, contains, notContains, startsWith, endsWith, matches, greaterThan,
  greaterOrEqual, lessThan, lessOrEqual, exists, notExists, isEmpty, notEmpty, isType.
  An edge with no input is a run connection: when `from` leaves by `port`, `to` runs with that output as
  its input. An edge with input is a wire that fills one value of `to`: input is var:<name> (a variable of
  the node or of its request), arg:<name> (an mcp or mail argument) or message (a stream's message); path picks a
  part of the source's output, e.g. [\"body\", \"items\", 0, \"id\"].
  Text fields may hold {{input.body.id}} (what the node before produced), {{nodes.<id>.headers.location}}
  (what an earlier node did), {{flow.<input>}} (an input of the run) and {{variables}} of the environment.

  list
  create --steps <file|-> [--name <text>] [--folder <path>] [--update]
                                         Compile a step file into a new flow (`-` reads stdin); prints one line
                                         per step, then `saved flow \"Checkout\" · 4 steps`. A problem (exit 2
                                         for a bad step, 3 for an unknown request) saves nothing. A flow of that
                                         name is refused; --update replaces its steps (safe to rerun).
  update <id|name> --steps <file> [--name <text>]
                                         Compile the file again into that flow, keeping its id and inputs
  show <id|name> [--steps]               Inputs with their defaults, a line flow as steps
                                         (`2 POST /carts  Create cart  extract cartId=.id`) or else the nodes
                                         with the request each runs, and what the engine finds wrong.
                                         --steps prints the step file (exit 2 when the flow is not a line)
  run <id|name> [--input <name=value>]... [--var <k=v>]... [--env <name>] [--fresh-session] [--verbose]
      [--timeout <seconds>] [--max-events <n>] [--max-body <bytes>]
                                         Run it; one line per request (or failed node), then `flow passed · 5
                                         steps · 166ms` or `flow failed at step 3`. Only a failed step shows
                                         its body (384 bytes); exits 1 when the run or a test fails.
                                         --input: a value for an input the flow declares (repeatable)
                                         --var, --env: variables / environment over the environment's, as on a send
                                         --fresh-session: cookies of a jar of its own, dropped at the end
                                         --verbose: every step's body, cut at --max-body (default 2048; 0: all)
                                         --timeout: stop the run after that long (0: no limit)
                                         --max-events: stop after that many stream messages
                                         With --json nothing is printed but the run's report
  loadtest <id|name> --instances <n> [--input <name=value>]... [--timeout <seconds>] [--max-events <n>]
                                         Run it <n> times at once (1 to 10000) and print how many passed and
                                         failed, how long an instance and each node took, and what failed how
                                         often. Exits 1 when an instance fails. The other options are those of
                                         run, for every instance alike. An instance is a user of its own: it
                                         has its own cookies and keeps the variables its scripts set. It fails
                                         as a run does (a failed test fails it unless its node ignores tests).
                                         A flow with an MCP node is refused.";

const VAULT: &str = "Usage: bifurc vault <verb>

[beta] Vaults are unstable and still under development: how they store data may change, and a local vault is
never synced. Keep your own copy of any secret you store here.

Secrets, used as {{vault.SECRET}} (and the signing key of {{$jwt …}}, see `jwt`). No vault puts a value in the
workspace's repository. A local vault keeps its values sealed with a passphrase on this device only, and is the
only kind whose secrets are edited here. A linked vault pulls every secret of one source in a secret manager
(1Password, AWS, Azure, Google, HashiCorp Vault, OpenBao, Bitwarden, Doppler) through that manager's own
command line program; its secrets are changed in the manager, and only the source is synced.
A vault is sealed or unsealed. Unsealing lasts until the vault is sealed or the engine stops, whether it was
unsealed here or in the desktop app. A command that needs a sealed vault unseals it: a local one asks for the
passphrase, a linked one pulls its source (which takes a person at a terminal, or the desktop app).

  list                                   Vaults, their provider, whether each is sealed, and their secret names
  create <name>                          A local vault: asks for a new passphrase (twice); it is unsealed
  create <name> --provider <id> [--setting KEY=value]... [--credential-stdin]
                                         A linked vault and its source, e.g. --provider 1password --setting
                                         item=Stripe, or --provider aws --setting secretId=prod/app. The token
                                         from stdin stays on this device. Providers and their settings:
                                         bifurc vault providers
  set <vault> <SECRET>                   A local vault: asks for the value (hidden; or --value-stdin)
  test <vault>                           A linked vault: pull its source once and name what it holds (no values)
  setup <vault> [--setting KEY=value]... [--credential-stdin | --clear-credential]
                                         A linked vault on this device: its source, this device's token
  approve <vault>                        Accept a linked vault's source on this device: needed once per device,
                                         and again after a sync changed it
  unseal <vault>                         Asks for the passphrase of a local vault
  seal <vault>
  passphrase <vault>                     Asks for the passphrase and for a new one (twice)
  run <vault> -- <command…>              Run the command with the vault's secrets as environment variables,
                                         e.g. bifurc vault run api_keys -- npm run dev
                                         Exits with the command's exit code

BIFURC_VAULT_PASSPHRASE or --passphrase-stdin give the passphrase without a prompt, and
BIFURC_VAULT_NEW_PASSPHRASE the new one of passphrase.";

const ACCOUNT: &str = "Usage: bifurc account <verb>

GitHub sign-in, per workspace; only needed to sync with a remote.

  list
  login                                  Shows a code to enter on GitHub, then waits
  repos <login>                          Repositories the account owns or was given access to";

const FOLDERS: &str = "Usage: bifurc folders <verb>

Requests, mocks, flows and rules are each kept in a tree of folders; --tree says which. A folder is named
by its id. An item is moved to a folder by setting its folderId: bifurc mocks patch <mock> --data
'{\"folderId\": \"<id>\"}'.

  list --tree request|mock|flow|rule     The folders of one tree of the active workspace";

const RUNNER: &str = "Usage: bifurc runner <verb>

Sends every request of a folder of the request tree, in order, with its scripts and tests.

  run <folder> [--bail] [--var <k=v>]... [--env <name>] [--fresh-session] [--verbose] [--max-body <bytes>]
                                         <folder>: id, path (auth/admin) or name. One line per request, then
                                         `5 run · 4 passed · 1 failed · 812ms`; only a failed one shows its
                                         body. Exits 1 when a request fails or a test does.
                                         --bail: stop after the first failure; --verbose: every body";

const CONTRACT: &str = "Usage: bifurc contract check | update-mock <mock> | snapshot [options]

Do the mocks the frontend relies on still match what the backend really answers? Each enabled mock is paired
with a saved REST request of the same method and path ({{var}} segments match any one segment, query and host
are ignored). The request is sent, and status, content type and body shape (keys, types, array elements; never
values or headers) are compared.

  check                                  One line per paired mock, the differences under a drifted one, then a count
  --mock <name>                          Only this mock (also when disabled); its reason is shown when unpaired
  --folder <mock folder>                 Only the mocks in this folder and below
  --all                                  Disabled mocks too
  --ignore <glob>                        Leave out differences whose path matches; * is any run of characters,
                                         e.g. '.meta.*' or '.items[].debug'. Repeatable
  --from-capture                         Compare with the newest captured real answer (not a mock's) instead
  --from-snapshot                        Compare with the stored snapshots only; sends nothing
  --openapi <file>                       Compare with an OpenAPI 3 / Swagger 2 file (JSON or YAML) instead: the
                                         first 2xx JSON response schema of the operation with the mock's method
                                         and path ({id} matches any one segment; the servers[0].url / basePath
                                         prefix is optional). Sends and stores nothing; rows end `(openapi)`;
                                         a mock without an operation is unpaired (`not in the spec`). In an
                                         object with a `required` list only those properties count (a mock may
                                         omit or carry optional ones); without one, all do. Not with the two above
  --var k=v  --env <name>  --fresh-session   As for requests send
  --json  --quiet                        Machine-readable; or nothing but the exit code

check SENDS the paired real requests (POST, DELETE and the like too); --from-capture sends nothing. A send is
never answered by a mock. Left is the mock, right the real answer: `+ .items[].discount (number)` means the real
API has it and the mock lacks it, `- .x` the reverse, `~ status 201 → 200` mock then real.
Mocks with no single saved request (none, several, or a regex pattern) are counted as unpaired; --json lists them.
Exit: 1 any drift, else 4 a real request failed, else 0.
When a real request cannot be reached and a snapshot of it exists, the mock is compared with the snapshot and
the row ends `(snapshot)`; that counts as ok or drifted, not failed.

  update-mock <mock>                     Rewrite the mock's body to the real shape, keeping its values where a key
                                         stays; also its status when it differs. Headers stay. Sends the request
                                         (or --from-capture). Prints the fixed differences, then `updated mock`
  snapshot [--mock] [--folder] [--all]   Store the shape of each paired request's answer in the workspace
                                         (contracts/, committed with it): types only, never a value. Sends each
                                         request once. Exit 4 if a send failed, after saving the rest";

const CAPTURE: &str = "Usage: bifurc capture <verb>

What went through the proxies: each exchange with its request and its response.

  list [--last N] [--status 4xx|422|!2xx] [--method M] [--host H] [--path P*] [--since 2m|1h|#id]
       [--origin real|mock|mapped|rule|error|server|webhook] [--grep text] [--pinned]
                                         One line per entry, newest first (default 20): #id time method
                                         host/path status duration origin. Times are UTC; #id* is pinned.
  show <entry> [--body] [--headers] [--req-body] [--req-headers] [--select <path>] [--max-body N]
                                         The response as `requests send` prints it (--out, --raw, --quiet,
                                         --expect* too); --req-* show the request (secrets masked)
  show <entry> --logs [--context N] [--service <name>]
                                         Only the dev-service log lines that carry the entry's trace id (the
                                         proxies send it as x-bifurc-trace; settings update --traceheader); no
                                         line has it: lines near the request mentioning its path, marked ≈
  diff <a> [<b>] [--mock <name>] [--request <name>] [--shape] [--var K=V] [--env <name>]
                                         Two sides (entries, a mock, a saved request that is sent now):
                                         + .new (number), - .gone, ~ .a 1 → 2; --shape: no values
  watch [filters] [--count N] [--timeout S]
                                         One JSON line per new matching entry until stopped
  pin <entry>...                         Keep entries beyond the buffer limit (200; settings update
                                         --capturelimit N); pinned ones do not count toward it
  unpin <entry>...                       Let them age out again
  An <entry> is a full id, #tail or tail (the end of the id, as `list` prints it).
  mock <entry>                           Save a mock that answers as the captured exchange did
  request <entry>                        Save a request like the captured one";

const COOKIES: &str = "Usage: bifurc cookies <verb>

The cookies the workspace's requests were given and send back. Values print masked.

  list [--domain <d>] [--reveal]         One line per cookie; --reveal shows values on a terminal
  set <domain|url> <name>=<value>        Seed a cookie (host-only, path /), e.g. a feature flag
  clear [--domain <d>]                   Forget all cookies, or one domain's
  configure --clear true|false           Forget cookies when the engine restarts (the default), or keep them,
                                         and the sessions' jars and variables, through a restart";

const SESSION: &str = "Usage: bifurc session [show | reset]

A named session (--session <name> or BIFURC_SESSION) keeps its own cookie jar, runtime variables and, with
`env use`, its own environment, so two agents (or an agent and you) never clash. Saved requests, mocks, flows
and environments stay shared. Without a name you are the default session: the app's jar and selected
environment. The jar and the variables live as long as the engine, or across restarts after
`bifurc cookies configure --clear false`.

  show                                   `session frontend · 2 variables · env dev · cookies 1 domain`
  reset                                  Empty the session's jar and variables and forget its environment
                                         (the default session: only the variables --extract and vars set kept)
Resolution: --var, then the session's variables, then the environment, then Global. A script's
bc.environment.set in a named session stays in the session and not in the environment's file.";

const CHANGES: &str = "Usage: bifurc changes [--since <seq|2m|1h|time>] [--mine] [--json]

What changed in the workspace since this session last asked, oldest first, one line each: the kind, the name,
what was done (and which fields), who did it (`session:<name>`, `cli`, `app`) and when. Your own changes are
left out (--mine includes them). Held in memory since the engine started (the audit log keeps the full
history; `history log` shows the session of each commit).
Name the session with --session <name> or BIFURC_SESSION; without one the cursor is the command line's own.

  (no option)                            Show what is new and move this session's cursor past it
  --since <seq|2m|1h|2d|time>            Show everything after a sequence number, a time ago or a UTC time;
                                         the cursor stays
  --mine                                 Include the changes this session made itself
  --json                                 {schemaVersion, changes: [{seq, ts, kind, id, name, action, fields, by}], cursor}";

const CLAIM: &str = "Usage: bifurc claim [--release] [--force] <request|mock|flow|env> <name> | bifurc claims

Lock an item you are editing. Others can still read and use it (show, send, run) but their update, delete or
enable/disable is refused with exit 2 naming the holder. Your own writes renew the claim; it lapses 30 minutes
after the last one, is released with --release, or when the desktop app that made it disconnects. Claiming an
item someone else holds is refused unless --force (take over; the old holder sees it in `changes`). Deleting
the item drops its claim. Unnamed runs all share the holder `cli`, so they never lock each other: name the
session with --session or BIFURC_SESSION to be told apart. Claims live in the engine's memory.

  claim <kind> <name>                    `claimed mock \"Get orders\"`, or `… — was held by session:frontend 3m ago`
  claim --release <kind> <name>          `released mock \"Get orders\"` (only the holder, else --force)
  claims                                 One line per claim: `mock  \"Get orders\"  by session:backend  3m ago`
  --json                                 {schemaVersion, claim, previous} / {schemaVersion, claims: [{id, kind, name, by, ts}]}";

const VARS: &str = "Usage: bifurc vars <verb>

The runtime variables of the session, in memory: what --extract name=<path> on requests send and curl stores,
and what you set. In the default session they are the command line's own: the app never sees them.
Name the session with --session <name> or BIFURC_SESSION.

  list [--reveal]                        KEY value lines; secret-looking names print masked
  set <KEY=VALUE>...                     Set variables; {{KEY}} resolves in the session's requests
  clear [<KEY>...]                       Remove the named variables, or all of them";

const SYNC: &str = "Usage: bifurc sync <verb>

A workspace is a git repository: every saved item is a file, a sync is a commit and a push. bifurc
workspaces sync commits and pushes everything at once.";

const HISTORY: &str = "Usage: bifurc history <verb>

Who changed what: the audit log of the workspace, and the commits of one file.";

const EXPORT: &str = "Usage: bifurc export <verb>

An export is Bifurc JSON; bifurc import run reads it back.";

const IMPORT: &str = "Usage: bifurc import <verb>

Reads a file of another tool (Postman, Insomnia, OpenAPI, HAR, …) or a Bifurc export; bifurc export formats
lists the kinds and the formats of each.";

const PROXY: &str = "Usage: bifurc proxy <verb>

The forward proxy (rules, mocks, capture) and the reverse proxy (<sub>.localhost mappings).";

const SETTINGS: &str = "Usage: bifurc settings <verb>

  show                                   The ports, and whether HTTPS, telemetry and the update check are on";

const TLS: &str = "Usage: bifurc tls <verb>

The root certificate HTTPS interception signs with. HTTPS itself is switched with bifurc settings update
--https true|false.";

const SERVICES: &str = "Usage: bifurc services <verb>

Dev servers the engine runs in the background (they outlive this command, end with the engine, and are
stopped as a whole process tree). A definition is saved in the workspace (devservices/); the output of each
is kept in memory, last 5000 lines. Read it with: bifurc logs <service> [--errors] [--since 2m] [--grep x] [--last 50]
(--errors: warn/error lines and stack traces, repeats as `line ×42`). Free a port with: bifurc port free <port> [--kill]

  list                                   Local processes listening on a port (any process, not only these)
  define <name> --cmd <command> [--port <n>] [--cwd <dir>] [--vault <vault>] [--env KEY=VALUE]... [--log-file <path>]
                [--mapping <name>]
                                         Save a service; --cwd is stored as an absolute path. Do not put secrets
                                         in --env (it is a workspace file): use --vault, whose secrets are
                                         injected like `vault run` (sealed and no terminal: exit 6)
                                         --log-file: a file the service writes; the engine follows it into the same
                                         output (stream file) while the service runs
                                         --mapping: a .localhost name (`api` is api.localhost); once the service
                                         runs, the engine finds the port its processes open and points that
                                         mapping at it, making the mapping when there is none
  up [<name>|--all] [--wait] [--timeout 30s]   Start (default: all); --wait blocks until the port listens, exit 4 on
                                         timeout with the last lines of output
  down <name>|--all                      Stop the whole process tree
  restart <name> [--wait] [--timeout 30s]   Stop and start again
  remove <name>                          Stop and delete the definition
  ps                                     One line each: name, state, port, pid, uptime, health. A crashed service
                                         shows `crashed (exit 1) 12s ago` and its last 5 error lines
  show <name>                            The definition; secret-looking env values masked
  snippet <express|fastify|next|fastapi|django|go>
                                         A one-line middleware that logs the trace header, for
                                         bifurc capture show <id> --logs. Unknown stack: exit 2
  --passphrase-stdin                     With up, restart: the vault passphrase from stdin";

const LOGS: &str = "Usage: bifurc logs <service> [--errors] [--since 2m] [--grep x] [--last 50]

The recent output of a dev server (bifurc services), plain lines, the last 50 by default.

  --errors                               Only warn/error lines and stack traces; repeated lines as `line ×42`
  --since <30s|2m|1h>                    Only lines from that long ago
  --grep <text>                          Only lines containing the text (any case)
  --last <n>                             At most the last n lines (default 50)";

const PORT: &str = "Usage: bifurc port free <port> [--kill]

Who holds a TCP port on this machine: `3000 held by node (pid 4242)`, or `free` (exit 0).

  free <port>                            Show the process holding the port
  free <port> --kill                     Stop it with everything it started";

const FAULTS: &str = "Usage: bifurc faults <verb>

Make the real backend misbehave, to check retries, timeouts and error screens. A fault is a rule on a target
`host[:port][/path-prefix]` (`*.example.com` allowed) that hits proxy traffic: the forward proxy (http and
intercepted https) and the reverse proxy. Not the local mock server, not `requests send` or `curl`. A plain
https tunnel (interception off) only meets host-wide latency, drop and reset (see: bifurc tls status).
Faults live in the running engine and are lost when it restarts; `bifurc status` lists them.

  add <target> --latency <ms|2s>         Delay each matching request, then let it go on
  add <target> --status <code> [--rate 30%]
                                         Answer at once with that status (header x-bifurc-fault); upstream not called
  add <target> --drop [10%]              Never answer (held open up to 60 s); bare = every request
  add <target> --reset [5%]              Close the connection with no answer
                                         --rate N% applies to latency and status (--latency and --status combine);
                                         drop and reset take their own rate and stand alone. 0 < rate <= 100
                                         Prints `fault #1k3f: api.localhost/orders → 429 at 30% (proxy traffic)`
  list                                   `#1k3f  api.localhost/orders  429 at 30%  12 hits`, or `no faults`
  clear [<id>]                           `cleared 2 faults`, or `cleared #1k3f`. Exit 3 for an unknown id";

const RECORD: &str = "Usage: bifurc record <verb>

Record the real answers of some hosts, as they pass through the proxy, into a cassette: the file
`cassettes/<name>.json` of the workspace. Only proxied traffic counts (not mocks, not the mock server, not
webhooks); https:// hosts need HTTPS interception (see: bifurc tls status). Secrets in headers, query
parameters and JSON or form bodies are masked as `••••` while recording. One recording at a time.

  start --hosts a.com,b.com --cassette <name>
                                         Start recording; `*.example.com` matches subdomains. A cassette of the
                                         same name is replaced (the old one is in the history). Exit 2 when
                                         one is already recording
  stop                                   Save and commit it: `saved cassettes/x.json · 12 interactions · 3 values
                                         masked`. Exit 3 when nothing records
  status                                 `recording x · 12 interactions · a.com`, or `not recording`
  list                                   The cassettes of the workspace: name, interactions, hosts, when recorded
                                         (see: bifurc replay --help)";

const REPLAY: &str = "Usage: bifurc replay <cassette> [--passthrough] | stop | status

Serve a recorded cassette (see: bifurc record --help) instead of the real hosts, through the proxy and the
local mock server (there, with no hosts to go by, only recorded requests are answered and the rest go on to
the mocks). A request matches a recorded one by method, path, query and body; headers are never
compared. Masked values (`••••`) match anything; timestamps, idempotency keys, nonces and request ids are
ignored. The same request repeated gets the recorded answers in order, then the last one again. A replayed
answer shows in `capture` as via mock, target `cassette:<name>`. One replay at a time, and not while recording.
https:// hosts need HTTPS interception (see: bifurc tls status).

  <cassette> [--passthrough]             Start replaying `cassettes/<cassette>.json`: `replaying checkout · 12
                                         interactions · api.stripe.com`. A request the cassette does not hold
                                         is a 404 `x-bifurc-cassette: unmatched` naming the nearest recorded
                                         ones; with --passthrough it goes to the real host instead. Exit 3
                                         when there is no such cassette, 2 when one is already running
  stop                                   `stopped x · 10 served · 0 unmatched`; lists each unmatched request
                                         (`✗ GET url`) and exits 1 when there were any. Exit 3 when nothing
                                         replays
  status                                 `replaying x · 3 served · 1 unmatched`, or `not replaying`";

const TYPES: &str =
    "Usage: bifurc types <request> [--lang ts|zod|python|go] [--out <file>] [--name <TypeName>] [--send]

The type of what a saved REST request answers, inferred from its recorded responses and the captured calls with
the same method and path ({{var}} and :var segments match any one segment), merged: a field missing from some
samples is optional, null adds `| null`, 1 and 1.5 together are a number, different kinds make a union. Only
2xx JSON bodies count. Prints the code and nothing else, so it can be piped.

  --lang <ts|zod|python|go>              The language (default ts); --ts --zod --python --go are shorthands
  --out <file>                           Write the code there and print `saved <file> (N samples)`
  --name <TypeName>                      The type's name (default: the request's name in PascalCase + Response)
  --send                                 Send the request first and use that answer too
  --var k=v  --env <name>  --fresh-session   With --send, as for requests send
  --json                                 {schemaVersion, name, lang, samples, code}

The first line states the source. Python needs 3.11+ (NotRequired). Exit 3 when there is no JSON response yet.";

const OPENAPI: &str = "Usage: bifurc openapi infer [--folder <folder>] [--out <file>] [--title <text>]

Builds an OpenAPI 3.0.3 document (JSON) from the saved REST requests, their recorded and captured answers, and the
enabled mocks. One operation per method and path ({{id}} and :id segments become {id}); per status, a schema
merged from every JSON answer seen (a field missing from some is not required, null makes it nullable, 1 and 1.5
together are a number); a JSON request body gives requestBody; the URL's query gives parameters. A mock with no
saved request is an operation too; regex mocks are skipped. The first http(s) host seen is `servers[0]`.
`contract check --openapi <file>` accepts the result.

  --folder <folder>                      Only the requests in this folder and below (and the mocks of their paths)
  --out <file>                           Write the document there and print
                                         `saved f.json · 4 operations · 6 responses from 11 samples`
  --title <text>                         info.title (default \"Bifurc API\")
  --json                                 {schemaVersion, operations, responses, samples, document}

Without --out the document is printed and nothing else. Exit 3 when there is no request to describe.";

const JWT: &str = "Usage: bifurc jwt <decode|mint>

  decode <token> [--check] [--json]
  decode --from-jar <host> [--check] [--json]
                                         Header, claims, and exp / nbf / iat as a time and how far away it is.
                                         The signature is not verified. --from-jar decodes the JWT-shaped
                                         cookies of the host (or a parent domain) in this session's jar and
                                         prints `cookie <name>` first; none is exit 3. --check exits 1 when the
                                         token is expired or not valid yet. Not a JWT, or encrypted (JWE): exit 2
  mint --key-from-vault <vault> [--claims '<json>'] [--exp 5m|none] [--secret KEY] [--alg A] [--header '<json>']
                                         Sign a token with a vault secret and print only the token. --claims is
                                         a JSON object; iat is added, and exp (default 15m; 30s, 5m, 1h, 2d, or
                                         none) unless the claims have their own. --secret picks the key (default:
                                         the only secret, else JWT_KEY). --alg HS256 HS384 HS512 RS256 ES256
                                         (default: from the key; a PEM private key signs RS256 or ES256, else
                                         the text is an HMAC secret). --header adds header members. A sealed
                                         vault asks for its passphrase (--passphrase-stdin) or exits 6

As a variable, in any request field: {{$jwt role=admin exp=5m}} is a fresh token (iat = now) each time it is
sent. Space-separated key=value pairs; a value may be \"double quoted\" to hold spaces. Every key is a claim
(sub=42 is the number 42, sub=\"42\" the text \"42\"; true, false, null, [..] and {..} are JSON) except
exp (30s, 5m, 1h, 2d or none; default 15m), alg, kid (a header member), vault and secret (the key, chosen as
for mint). Without vault= the key is the JWT_KEY secret of the one unsealed vault that has it. If no token can
be made (vault sealed, no key, bad value) the text stays as written and the send says why on a `!` line
(`warnings` with --json). No variables inside the pair list. A preview that never shows secrets leaves it as written.";

const POLICY: &str = "Usage: bifurc policy <show|check>

Guardrails for agents. The workspace's policy.yaml (or policy.json) limits what the command line and MCP may send;
the desktop app is not held to it unless the file says so. Only a person edits the file: no command writes it.

  show [--json]                          The policies, one line each (`no policy file` when there is none). A file
                                         that cannot be read is printed as the error, exit 1
  check <METHOD> <url> [--env name] [--json]
                                         What a call would get, without sending it: exit 0 allow, 7 denied,
                                         6 held for a person. --env judges by that environment instead of the
                                         one selected

apply_to: [cli, mcp]               # default; cli and mcp are one switch (both connect as cli); `app` adds the desktop app
policies:
  - name: no-prod-writes
    deny: { env: prod, methods: [DELETE, PUT, PATCH, POST] }
  - name: local-only
    allow_hosts: [\"*.localhost\", localhost, 127.0.0.1]
  - name: staging-deletes
    require_human: { env: staging, methods: [DELETE] }

deny and require_human match on env (environment name; glob or list), methods (case-insensitive, \"*\" any),
hosts (globs; *.x.com is its subdomains; the port is ignored) and paths (globs on the URL path: * stays in a
segment, ** crosses them); no key matches everything. A call to a host that allow_hosts does not list is blocked.
Top-level deny:/allow_hosts:/require_human: with no policies list is one unnamed rule each. deny and allow_hosts
are checked first (first in the file wins), then require_human. A blocked call exits 7 with
`blocked by policy \"no-prod-writes\": DELETE https://api.prod.x/orders/1`; a require_human call waits for a
person (see: bifurc approvals --help), exit 6 if nobody answers in time. A run (runner, flows) stops at its first
blocked request. A file that cannot be read blocks every
guarded call (exit 7 `policy file invalid: ...`) until a person fixes it; quote a bare * in YAML. If policy.yaml and
policy.json both exist, policy.yaml is used.";

const APPROVALS: &str = "Usage: bifurc approvals <list|approve|deny>

Calls a require_human policy holds (see: bifurc policy --help). The agent's call waits in the engine, by default 5
minutes (setting approvalTimeoutSeconds, 10-3600); a person decides here, in their own terminal.

  list [--all] [-w workspace] [--json]   What waits for a person, oldest first; --all adds the last 100 decided
  approve <id> [--reason text]           Let the call through. <id> is the id, #tail or tail that list shows
  deny <id> [--reason text]              Refuse it; the agent's call fails with exit 7 and says who and why

approve and deny need stdin and stdout to be a terminal, else exit 2: an agent's shell cannot approve its own call.
They are not in MCP. If nobody answered in time the call exits 6 with `still pending as #<id>`; the item stays
pending for 30 minutes, and approving it late lets the same call, repeated within 10 minutes, through once.
`bifurc status` shows `approvals N pending`. Every block, request and decision is kept, one JSON line each, in
<data dir>/audit/policy.jsonl (also the engine log and `bifurc changes`).";

const WEBHOOKS: &str = "Usage: bifurc webhooks <verb>

The engine receives webhooks on a local port (127.0.0.1) and captures each one with its exact headers and raw
body (origin webhook), so a signature check still passes when it is sent again. See them with
`capture list --origin webhook` and `capture show <id>`; `status` shows `webhooks :4020`.

  listen [--name x] [--folder f] [--url <target>]
                                         Print a public address (a cloudflared quick tunnel; install it in
                                         onboarding or Settings > Requests) and wait up to 10 minutes for one
                                         webhook. What arrives (payload, headers, signature header name) is saved
                                         as a webhook request: --name (default \"Captured webhook\"), in --folder,
                                         sent to --url. The Capture button of a webhook request does the same
  stop [<name|port>]                     Stop that listener, or every one
  list [--name x] [--last 20]            #id, time, method, URL, status, origin, listener; newest first
  show <id> [capture show flags]         As `capture show`, for a webhook only (--req-body, --req-headers, ...)
  save <id> --as-request [--name x] [--folder f]
                                         Save it as a request (to the forward URL when it had one)
  fixtures                               The sample events: stripe.checkout.session.completed, github.push
  trigger <fixture> [--to <url>] [--name x] [--vault v [--secret KEY]] [--patch '<path>=<value>'] [output flags]
                                         Send a sample event (fresh ids, compact JSON). Goes to --to, else the
                                         one running listener (--name picks) so it is captured and forwarded.
                                         --vault signs it with that secret (default STRIPE_WEBHOOK_SECRET or
                                         GITHUB_WEBHOOK_SECRET): stripe-signature or x-hub-signature-256.
                                         --patch edits the payload before signing. Prints the response as
                                         `requests send` does";

const MAIL: &str = "Usage: bifurc mail <verb>

The engine runs an SMTP server on 127.0.0.1:1025 (settings update --mailport), no login, no TLS: point the
app under test at it and read what it \"sent\". A mail goes to the workspace active when it arrives; each
workspace keeps its last 200 on this machine (never in its repository). `status` shows `mail :1025 (3)`; `off (reason)` when the port could not be bound.

  list [--to <address>] [--last 20]      #id, time, recipient, subject; newest first. --to is a whole address,
                                         or part of one when it has no @
  show <id> [--html|--text]              From, To, Subject and the text; with a flag only that body. <id> is
                                         the #tail that list shows
  last [--to <address>] [--wait 30s]     The newest mail (as show). Exit 3 when there is none; --wait holds on
                                         for one (exit 3 after the time). A mail from before the command
                                         counts: run `mail clear` before the app sends
      --otp                              Print only the first standalone 4-8 digit code (subject, then text,
                                         then html); exit 1 when the mail has none
      --link [--link-match <text>]       Print only the first http(s) link, or the first containing the text;
                                         exit 1 when there is none
  clear                                  Drop every mail

A flow waits for mail with a step: - mail: { to: \"{{email}}\", timeout: 30s, extract: { otp: otp, link: link } }";

const ENGINE: &str = "Usage: bifurc engine <verb>

  start [--transport socket|ws] [--no-tray]   Start a standalone engine in the background
  stop                                   Stop it gracefully; the interfaces using it close too
  restart                                Stop it and start it again; the interfaces reconnect
  status                                 Where it runs, without opening a session";

const UPDATE: &str = "Usage: bifurc update [<verb>]

The engine reads the list of releases once a day and knows how this copy was installed. Nothing is installed
from here: a Store install is updated by the Store, a package manager's by its own command, and any other by
the file this names.

  status                                 What the engine last found (the default)
  check                                  Ask now";

/// The name a command group is dispatched and documented under, whichever way it was spelled.
pub fn canonical_group(group: &str) -> &str {
    match group {
        "workspace" => "workspaces",
        "environment" | "environments" => "env",
        "mapping" => "mappings",
        "rule" | "proxy-rules" | "proxy-rule" => "rules",
        "mock" => "mocks",
        "request" => "requests",
        "healthcheck" | "healthchecks" | "health-check" | "health-checks" => "health",
        "flow" => "flows",
        "vaults" => "vault",
        "accounts" => "account",
        "service" => "services",
        "folder" => "folders",
        "cookie" => "cookies",
        "git" => "sync",
        "audit" => "history",
        "setting" | "config" => "settings",
        "cert" | "certificate" | "https" => "tls",
        "webhook" => "webhooks",
        other => other,
    }
}

/// The help of one command group, when it has its own: what is written here, then the verbs that are rows
/// of `direct.rs`.
/// Every group with its own help, by its canonical name.
const GROUPS: &[(&str, &str)] = &[
    ("workspaces", WORKSPACES),
    ("env", ENV),
    ("mappings", MAPPINGS),
    ("rules", RULES),
    ("mocks", MOCKS),
    ("contract", CONTRACT),
    ("requests", REQUESTS),
    ("request-types", REQUEST_TYPES),
    ("health", HEALTH),
    ("flows", FLOWS),
    ("vault", VAULT),
    ("account", ACCOUNT),
    ("services", SERVICES),
    ("logs", LOGS),
    ("port", PORT),
    ("mail", MAIL),
    ("types", TYPES),
    ("openapi", OPENAPI),
    ("webhooks", WEBHOOKS),
    ("jwt", JWT),
    ("policy", POLICY),
    ("approvals", APPROVALS),
    ("faults", FAULTS),
    ("record", RECORD),
    ("replay", REPLAY),
    ("engine", ENGINE),
    ("update", UPDATE),
    ("folders", FOLDERS),
    ("runner", RUNNER),
    ("capture", CAPTURE),
    ("cookies", COOKIES),
    ("session", SESSION),
    ("vars", VARS),
    ("changes", CHANGES),
    ("claim", CLAIM),
    ("claims", CLAIM),
    ("sync", SYNC),
    ("history", HISTORY),
    ("export", EXPORT),
    ("import", IMPORT),
    ("proxy", PROXY),
    ("settings", SETTINGS),
    ("tls", TLS),
    ("agent", AGENT),
    ("curl", CURL),
    ("wait", WAIT),
    ("setup", SETUP),
];

pub fn group_usage(group: &str) -> Option<String> {
    group_usage_of(group, false)
}

/// [`group_usage`] with each of the table's verbs in full: its details and every argument.
pub fn group_usage_long(group: &str) -> Option<String> {
    group_usage_of(group, true)
}

/// `bifurc mocks --help`: the group in about a screen. Each verb on one line with its arguments (no
/// description), the options of its verbs folded into one line, the group's examples; the rest is one
/// command away (`bifurc mocks update --help` for a verb, `--long` for everything).
pub fn group_usage_short(group: &str) -> Option<String> {
    let text = group_usage(group)?;
    let name = canonical_group(group);
    let mut out: Vec<String> = Vec::new();
    let mut rows: Vec<String> = Vec::new();
    let mut options: Vec<String> = Vec::new();
    let mut examples: Vec<String> = Vec::new();
    // A row under a paragraph ("Body of a rest request", "Scenarios: …") belongs to that note, not the verbs.
    let mut under_note = false;
    for (i, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if i == 0 {
            out.push(line.to_string());
            continue;
        }
        if trimmed.is_empty() {
            under_note = false;
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if indent == 0 {
            under_note = true;
            continue;
        }
        // The signature ends where its description column starts (three spaces or more).
        let signature = trimmed.split("   ").next().unwrap_or(trimmed).trim_end();
        let shorten = |text: &str, at: usize| -> String {
            if text.chars().count() <= at {
                text.to_string()
            } else {
                format!("{}…", text.chars().take(at - 1).collect::<String>().trim_end())
            }
        };
        if indent != 2 {
            // The arguments of a long signature go on under it ("[-d, --data <text> | --body-file <f>]").
            if trimmed.starts_with('[')
                && !under_note
                && let Some(last) = rows.last_mut()
            {
                last.push(' ');
                last.push_str(signature);
            }
            continue;
        }
        // A sentence at the rows' indent ("Every node has …", "op is one of …") is a note too.
        let mut words = signature.split_whitespace();
        let first = words.next().unwrap_or_default();
        let prose = !first.starts_with('-')
            && (first.starts_with(|c: char| c.is_ascii_uppercase())
                || words.next().is_some_and(|word| word.chars().all(|c| c.is_ascii_alphabetic())));
        if prose && !trimmed.starts_with("bifurc ") {
            under_note = true;
            continue;
        }
        if trimmed.starts_with("bifurc ") {
            if examples.len() < 2 {
                examples.push(format!("  {}", shorten(trimmed, 110)));
            }
        } else if trimmed.starts_with('-') {
            let option = shorten(signature, 32);
            if !options.contains(&option) {
                options.push(option);
            }
        } else if !under_note {
            rows.push(format!("  {signature}"));
        }
    }
    // A group with no verbs (curl: its help is its options) is short already.
    if rows.is_empty() {
        return Some(text);
    }
    {
        out.push(String::new());
        for row in rows {
            out.push(if row.chars().count() <= 150 {
                row
            } else {
                format!("{}…", row.chars().take(149).collect::<String>().trim_end())
            });
        }
    }
    if !options.is_empty() {
        out.push(String::new());
        let mut line = String::from("options:");
        for option in options {
            if line.len() + option.len() > 104 {
                out.push(line);
                line = String::from("        ");
            }
            line.push(' ');
            line.push_str(&option);
            line.push_str(" ·");
        }
        out.push(line.trim_end_matches(" ·").to_string());
    }
    if !examples.is_empty() {
        out.push(String::new());
        out.push("e.g.".to_string());
        out.extend(examples);
    }
    out.push(String::new());
    out.push(format!(
        "One verb in full: bifurc {name} <verb> --help · everything, with notes: bifurc {name} --help --long"
    ));
    Some(out.join("\n"))
}

/// `bifurc mocks update --help`, `bifurc help mocks update`: the rows of that one verb, in full, instead of the
/// whole group. `None` when the group has no such verb.
pub fn verb_usage(group: &str, verb: &str) -> Option<String> {
    let long = group_usage_long(group)?;
    let verb = verb.to_lowercase();
    let mut rows: Vec<&str> = Vec::new();
    let mut taking = false;
    let mut paragraph = false;
    let mut previous_was_text = false;
    for line in long.lines() {
        let indent = line.len() - line.trim_start().len();
        if line.trim().is_empty() {
            taking = false;
            previous_was_text = false;
            if !rows.is_empty() && !paragraph {
                rows.push("");
            }
            paragraph = false;
            continue;
        }
        let names_verb =
            || line.split(|c: char| !c.is_ascii_alphanumeric()).any(|word| word.eq_ignore_ascii_case(&verb));
        if indent == 2 {
            let first = line.split_whitespace().next().unwrap_or_default();
            // `--var` and its like under a verb's rows are that verb's options.
            taking = first.split('|').any(|word| word.eq_ignore_ascii_case(&verb))
                || (taking && first.starts_with('-'))
                || (paragraph && first.starts_with('-'));
        } else if indent == 0 {
            // A note that names the verb ("Output of send …") is about it, with the options under it.
            paragraph = !rows.is_empty() && (names_verb() || (paragraph && previous_was_text));
            taking = paragraph;
        }
        previous_was_text = indent == 0;
        if taking {
            rows.push(line);
        }
    }
    while rows.last().is_some_and(|row| row.is_empty()) {
        rows.pop();
    }
    rows.dedup_by(|a, b| a.is_empty() && b.is_empty());
    if rows.is_empty() {
        return None;
    }
    let group = canonical_group(group);
    Some(format!(
        "Usage: bifurc {group} {verb} …\n\n{}\n\n(the whole group: bifurc {group} --help --long)",
        rows.join("\n")
    ))
}

fn group_usage_of(group: &str, long: bool) -> Option<String> {
    let group = canonical_group(group);
    let own = GROUPS.iter().find(|(name, _)| *name == group)?.1;
    let rows = if long { direct::usage_long(group) } else { direct::usage(group) };
    Some(if rows.is_empty() { own.to_string() } else { format!("{own}\n\n{rows}") })
}

/// `bifurc help <words>` for words that are not a group: the lines of every help that hold all the words
/// (case aside), each after its group, at most 24. `None` when nothing matches.
pub fn search(words: &[&str]) -> Option<String> {
    let mut words: Vec<String> = words.iter().map(|w| w.to_lowercase()).filter(|w| !w.is_empty()).collect();
    // `help env password`: the lines of that group's help only.
    let only = match words.as_slice() {
        [group, _, ..] if GROUPS.iter().any(|(name, _)| *name == canonical_group(group)) => {
            Some(canonical_group(&words.remove(0)).to_string())
        }
        _ => None,
    };
    if words.is_empty() {
        return None;
    }
    let mut texts: Vec<(&str, String)> = vec![("overview", OVERVIEW.to_string())];
    if only.is_some() {
        texts.clear();
    }
    for (group, _) in GROUPS {
        if *group == "claims" || only.as_deref().is_some_and(|only| only != *group) {
            continue;
        }
        if let Some(text) = group_usage_long(group) {
            texts.push((group, text));
        }
        if let Some(lines) = examples(group) {
            texts.push((group, lines.join("\n")));
        }
    }
    if only.is_none() {
        texts.push(("all", USAGE.to_string()));
    }
    // The groups agents use most first, so their lines are the ones shown when there are many.
    const FIRST: [&str; 8] = ["overview", "curl", "requests", "env", "mocks", "session", "vars", "cookies"];
    texts.sort_by_key(|(group, _)| FIRST.iter().position(|first| first == group).unwrap_or(FIRST.len()));
    // A word matches whole (`each` is not `reach`); a line that has it as an option or a verb comes first.
    let whole = |line: &str, word: &str| {
        line.match_indices(word).any(|(at, _)| {
            let before = line[..at].chars().next_back();
            let after = line[at + word.len()..].chars().next();
            !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
        })
    };
    let mut found: Vec<(u8, String)> = Vec::new();
    for (group, text) in &texts {
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let lower = line.to_lowercase();
            if !words.iter().all(|word| whole(&lower, word)) {
                continue;
            }
            let first = &words[0];
            let score = if lower.contains(&format!("--{first}")) || lower.trim_start().starts_with(first.as_str()) {
                0
            } else if lower.starts_with("  ") {
                1
            } else {
                2
            };
            let mut hit = format!("{group:<9} {}", line.trim());
            let next = lines.get(i + 1).copied().unwrap_or_default();
            // A signature's description is on the next, deeper indented line; a sentence goes on on the next line.
            let continues = if line.starts_with("        ") {
                false
            } else if line.starts_with("  ") {
                next.starts_with("        ")
            } else {
                !next.is_empty() && !next.starts_with(' ')
            };
            if continues {
                hit.push_str(&format!(" {}", next.trim()));
            }
            if !found.iter().any(|(_, seen)| *seen == hit) {
                found.push((score, hit));
            }
        }
    }
    if found.is_empty() {
        return None;
    }
    found.sort_by_key(|(score, _)| *score);
    const SHOWN: usize = 12;
    let more = found.len().saturating_sub(SHOWN);
    let mut found: Vec<String> = found.into_iter().take(SHOWN).map(|(_, hit)| hit).collect();
    if more > 0 {
        found.push(format!("… {more} more lines; add a word to narrow it"));
    }
    Some(found.join("\n"))
}

/// Copy-paste examples of the groups agents use most, one command per line.
pub fn examples(group: &str) -> Option<&'static [&'static str]> {
    Some(match canonical_group(group) {
        "agent" => &[
            "bifurc agent init",
            "bifurc agent init --target both --skill",
            "bifurc agent init --dir ../api-repo --target claude",
        ],
        "curl" => &[
            r#"bifurc curl -X POST {{baseUrl}}/users -d '{"email":"a@b.co"}' --save "Create user" --folder auth"#,
            "bifurc curl -s http://api.localhost/users/1 --select .email",
            "bifurc curl http://api.localhost/health --expect-status 200",
            "bifurc curl -H 'Authorization: Bearer {{token}}' http://api.localhost/me --headers",
            r#"bifurc curl http://localhost:3000/me -H 'authorization: Bearer {{$jwt role=admin exp=5m}}'"#,
        ],
        "requests" => &[
            "bifurc requests list --folder auth --grep user",
            r#"bifurc requests send "Create user" --var email=x@y.co --expect-status 201 --select .id"#,
            r#"bifurc requests send "Get order" --env staging --body --max-body 500"#,
            "bifurc requests send --url http://api.localhost/ping --expect 'status < 300'",
            r#"bifurc requests show "Create user" --curl"#,
        ],
        "capture" => &[
            "bifurc capture list --status 4xx --last 5",
            "bifurc capture show #k3f9 --select .error",
            "bifurc capture list --host api.localhost --path /orders* --since 2m",
            "bifurc capture show #k3f9 --logs --context 5",
            r#"bifurc capture diff #k3f9 --mock "Get order" --shape"#,
        ],
        "contract" => &[
            "bifurc contract check",
            r#"bifurc contract check --mock "Get orders" --ignore '.meta.*'"#,
            "bifurc contract check --openapi openapi.yaml",
            r#"bifurc contract update-mock "Get orders""#,
            "bifurc contract snapshot --folder shop",
        ],
        "mocks" => &[
            r#"bifurc mocks create http://api.localhost/users/1 --status 200 -d '{"id":1}' -H "Content-Type: application/json""#,
            r#"bifurc mocks scenario "Get user" error500"#,
            "bifurc mocks serve --port 4010 --detach",
            r#"bifurc mocks hits "Get user" --last 5"#,
            r#"bifurc mocks create --from-request "Get user" --name "Get user""#,
        ],
        "flows" => &[
            "bifurc flows list",
            r#"bifurc flows validate "Login then list""#,
            r#"bifurc flows run "Login then list" --input user=ann --env dev"#,
            r#"bifurc flows run "Login then list" --fresh-session --verbose"#,
        ],
        "runner" => &[
            "bifurc runner run auth",
            "bifurc runner run auth/admin --bail --env staging",
            "bifurc runner run auth --var email=x@y.co --verbose",
        ],
        "env" => &[
            "bifurc env list",
            "bifurc env use dev",
            "bifurc env show",
            "bifurc env set dev baseUrl=http://api.localhost token=abc",
            r#"bifurc env auth dev --login "Login as admin""#,
        ],
        "cookies" => &[
            "bifurc cookies list",
            "bifurc cookies list --domain api.localhost",
            "bifurc cookies clear --domain api.localhost",
            "bifurc cookies clear",
        ],
        "session" => &[
            "bifurc session show --session frontend",
            "bifurc session reset --session frontend",
            "bifurc session show --json",
        ],
        "vars" => &[
            "bifurc vars list --session frontend",
            "bifurc vars set userId=7 --session frontend",
            "bifurc vars clear userId",
        ],
        "changes" => {
            &["bifurc changes --session frontend", "bifurc changes --since 10m", "bifurc changes --mine --json"]
        }
        "claim" | "claims" => &[
            r#"bifurc claim mock "Get orders" --session backend"#,
            r#"bifurc claim --release mock "Get orders" --session backend"#,
            r#"bifurc claim request "Create user" --json"#,
        ],
        "services" => &[
            r#"bifurc services define api --cmd "npm run dev" --port 3000 --cwd ./api --vault dev"#,
            "bifurc services up --all --wait --timeout 60s",
            "bifurc services ps",
            "bifurc services down api",
            "bifurc services snippet express",
        ],
        "types" => &[
            r#"bifurc types "Get orders""#,
            r#"bifurc types "Get orders" --lang zod --out src/schemas/orders.ts"#,
            r#"bifurc types "Get orders" --ts --out src/types/orders.ts --send"#,
            r#"bifurc types "Get orders" --python --name Order"#,
            r#"bifurc types "Get orders" --go --json"#,
        ],
        "openapi" => &[
            "bifurc openapi infer",
            "bifurc openapi infer --out openapi.json",
            "bifurc openapi infer --folder shop --title \"Shop API\" --out shop.json",
            "bifurc openapi infer --json",
        ],
        "webhooks" => &[
            "bifurc webhooks listen --name \"Stripe checkout\" --folder hooks --url http://localhost:3000/webhooks/stripe",
            "bifurc webhooks stop stripe",
            "bifurc webhooks list --name stripe --last 5",
            "bifurc webhooks trigger stripe --vault app --patch '.data.object.amount_total=500'",
        ],
        "jwt" => &[
            "bifurc jwt decode eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.c2ln",
            "bifurc jwt decode --from-jar api.localhost --check",
            "bifurc jwt decode --from-jar api.localhost --json",
            r#"bifurc jwt mint --claims '{"role":"admin"}' --exp 5m --key-from-vault jwt_dev"#,
            "bifurc jwt mint --key-from-vault jwt_dev --secret JWT_KEY --alg HS512 --exp none",
        ],
        "policy" => &[
            "bifurc policy show",
            "bifurc policy show --json",
            "bifurc policy check DELETE https://api.prod.x/orders/1",
            "bifurc policy check POST http://api.localhost/orders --env prod --json",
        ],
        "approvals" => &[
            "bifurc approvals list",
            "bifurc approvals list --all --json",
            "bifurc approvals approve 1k3f",
            "bifurc approvals deny 1k3f --reason \"not on a Friday\"",
        ],
        "faults" => &[
            "bifurc faults add api.localhost/orders --latency 2000",
            "bifurc faults add api.localhost/orders --status 429 --rate 30%",
            "bifurc faults add api.localhost/orders --drop 10%",
            "bifurc faults add api.localhost/orders --reset",
            "bifurc faults list",
        ],
        "record" => &[
            "bifurc record start --hosts api.stripe.com,api.openai.com --cassette checkout",
            "bifurc record start --hosts *.example.com --cassette example",
            "bifurc record status",
            "bifurc record stop",
            "bifurc record list",
        ],
        "replay" => &[
            "bifurc replay checkout",
            "bifurc replay checkout --passthrough",
            "bifurc replay status",
            "bifurc replay stop",
        ],
        "mail" => &[
            "bifurc mail clear",
            "bifurc mail list --to dana@x.test --last 5",
            "bifurc mail last --to dana@x.test --otp --wait 30s",
            "bifurc mail last --link --link-match /verify --wait 30s",
            "bifurc mail show #k3f9 --html",
        ],
        "wait" => &[
            "bifurc wait http://api.localhost/health --timeout 30s",
            "bifurc wait api-health --status 200",
            "bifurc wait --port 3000 --timeout 1m",
            "bifurc wait --capture --method POST --path /orders* --timeout 2m",
        ],
        _ => return None,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn words(text: &str) -> Vec<&str> {
        text.split(|c: char| !c.is_alphanumeric() && c != '-').collect()
    }

    /// A `bifurc …` command line parses, names a verb its group's help has, and only flags that help names.
    pub(crate) fn check_command(line: &str) {
        let argv = crate::curl::shell_words(line);
        assert_eq!(argv[0], "bifurc", "{line}");
        let group = argv[1].as_str();
        let Some(help) = group_usage(group) else { return assert_eq!(group, "status", "{line}") };
        let parsed = crate::args::parse_args(&argv[1..]).unwrap_or_else(|e| panic!("{line}: {e}"));
        let verb = parsed.positional(1).unwrap_or_default();
        assert!(matches!(group, "curl" | "wait" | "types") || help.contains(verb), "{line}: verb {verb}");
        for flag in parsed.names().into_iter().filter(|f| !["json", "help"].contains(f)) {
            let aliased = ["header", "data", "method"].contains(&flag);
            assert!(aliased || help.contains(&format!("--{flag}")), "{line}: --{flag}");
        }
    }

    #[test]
    fn the_short_overview_is_at_most_30_lines_and_names_the_commands_agents_use() {
        assert!(OVERVIEW.lines().count() <= 30, "{} lines", OVERVIEW.lines().count());
        for group in [
            "agent", "curl", "requests", "capture", "mocks", "flows", "runner", "env", "cookies", "session", "wait",
            "status",
        ] {
            assert!(words(OVERVIEW).contains(&group), "{group}");
        }
    }

    #[test]
    fn every_example_is_a_known_group_and_verb_with_flags_its_help_names() {
        for group in [
            "agent",
            "curl",
            "requests",
            "capture",
            "mocks",
            "contract",
            "flows",
            "runner",
            "env",
            "cookies",
            "session",
            "vars",
            "changes",
            "claim",
            "wait",
            "services",
            "mail",
            "webhooks",
            "jwt",
            "policy",
            "approvals",
            "faults",
            "types",
            "openapi",
            "record",
            "replay",
        ] {
            let list = examples(group).unwrap_or_else(|| panic!("{group} has no examples"));
            assert!((3..=5).contains(&list.len()), "{group}");
            for line in list {
                assert_eq!(crate::curl::shell_words(line)[1], group, "{line}");
                check_command(line);
            }
        }
        assert_eq!(examples("status"), None);
    }

    #[test]
    fn every_group_of_the_overview_has_its_own_help() {
        let mut groups = vec!["health", "services"];
        groups.extend(direct::verbs().iter().map(|verb| verb.words[0]).filter(|group| *group != "update"));
        for group in groups {
            assert!(USAGE.contains(&format!("\n  {group} ")), "{group} is not in the overview");
            assert!(words(OVERVIEW).contains(&group), "{group} is not in the short overview");
            let help = group_usage(group).unwrap_or_else(|| panic!("{group} has no help"));
            assert!(help.starts_with(&format!("Usage: bifurc {group} ")), "{group}");
        }
        assert_eq!(group_usage("status"), None);
    }

    #[test]
    fn the_overview_names_every_verb_of_the_tables() {
        for verb in direct::verbs() {
            let (group, name) = (verb.words[0], verb.words[1]);
            let line = USAGE
                .lines()
                .find(|line| line.starts_with(&format!("  {group} ")))
                .unwrap_or_else(|| panic!("{group}"));
            assert!(line.split([' ', '|', '[', ']']).any(|word| word == name), "{group} {name} is not in the overview");
            assert!(group_usage(group).unwrap().contains(&format!("\n  {name}")), "{group} {name} is not in its help");
        }
    }

    #[test]
    fn a_group_help_is_short_and_keeps_each_verb_its_options_and_where_the_rest_is() {
        let mocks = group_usage_short("mocks").unwrap();
        assert!(mocks.len() < 1300, "{}", mocks.len());
        assert!(
            mocks.contains("\n  update <id|name> [--url <pattern>]") && mocks.contains("[-d, --data <text>"),
            "{mocks}"
        );
        assert!(mocks.contains("{{path.id}}") && mocks.ends_with("bifurc mocks --help --long"), "{mocks}");
        assert!(!mocks.contains("Scenarios:") && !mocks.contains("error500"), "{mocks}");
        let requests = group_usage_short("requests").unwrap();
        for wanted in [
            "\n  send <id|name>",
            "\n  reflect <address>",
            "--var KEY=VALUE",
            "--pages page",
            "--body",
            "--select <jq>",
        ] {
            assert!(requests.contains(wanted), "{wanted}: {requests}");
        }
        assert!(!requests.contains("\n  rest "), "{requests}");
        let flows = group_usage_short("flows").unwrap();
        assert!(flows.contains("\n  run <id|name>") && !flows.contains("Every node"), "{flows}");
        // curl has no verbs: its help is its options, whole.
        assert_eq!(group_usage_short("curl"), group_usage("curl"));
        // Every verb a group's help lists is still on a line of the short one.
        for verb in direct::verbs() {
            let (group, name) = (verb.words[0], verb.words[1]);
            if let Some(short) = group_usage_short(group) {
                assert!(short.contains(&format!("\n  {name}")), "{group} {name}: {short}");
            }
        }
    }

    #[test]
    fn aliases_reach_the_same_help() {
        assert_eq!(group_usage("mock"), group_usage("mocks"));
        assert_eq!(group_usage("proxy-rules"), group_usage("rules"));
        assert_eq!(group_usage("healthchecks"), group_usage("health"));
        assert_eq!(group_usage("vaults"), group_usage("vault"));
    }
}
