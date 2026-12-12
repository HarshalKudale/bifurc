//! Commands an agent guesses from other CLIs: the unambiguous ones run as what they mean (`env get dev` is
//! `env show dev`, `session vars list` is `vars list`), and the rest get a "did you mean" naming the closest
//! verb or group.

use crate::usage::{canonical_group, group_usage};

/// Every group a command line can start with.
pub const GROUPS: &[&str] = &[
    "agent",
    "curl",
    "requests",
    "capture",
    "mocks",
    "flows",
    "runner",
    "contract",
    "env",
    "cookies",
    "session",
    "vars",
    "changes",
    "claim",
    "claims",
    "wait",
    "status",
    "setup",
    "workspaces",
    "mappings",
    "rules",
    "folders",
    "health",
    "sync",
    "history",
    "export",
    "import",
    "vault",
    "account",
    "proxy",
    "settings",
    "tls",
    "services",
    "logs",
    "port",
    "mail",
    "webhooks",
    "jwt",
    "policy",
    "approvals",
    "types",
    "openapi",
    "faults",
    "record",
    "replay",
    "engine",
    "update",
    "call",
    "commands",
    "help",
];

/// The verb a guessed `verb` of `group` stands for, when it can mean only that.
fn verb_for(group: &str, verb: &str) -> Option<&'static str> {
    Some(match (group, verb) {
        (_, "ls") => "list",
        (_, "get" | "view" | "describe" | "inspect") => "show",
        ("env", "select" | "switch" | "activate" | "set-active") => "use",
        ("requests", "run" | "exec" | "call" | "execute") => "send",
        ("flows" | "runner", "exec" | "execute" | "start") => "run",
        ("mocks", "start" | "run") => "serve",
        ("history", "list") => "log",
        _ => return None,
    })
}

/// `argv` with a guessed command rewritten to the one it stands for, and that command for a note; `None` when
/// the command line is not a known guess. `positionals` are the parsed positionals of `argv`.
pub fn rewrite(argv: &[String], positionals: &[String]) -> Option<(Vec<String>, String)> {
    let group = positionals.first()?.as_str();
    let canonical = canonical_group(group);
    let verb = positionals.get(1).map(String::as_str);
    // Where the group and the verb stand in `argv`: the first word that is each, in order.
    let at_group = argv.iter().position(|a| a == group)?;
    let at_verb = verb.and_then(|verb| argv[at_group + 1..].iter().position(|a| a == verb).map(|i| at_group + 1 + i));
    let mut out = argv.to_vec();
    match (canonical, verb) {
        // `session vars list` → `vars list`.
        ("session", Some("vars" | "variables")) => {
            out.remove(at_group);
            let at = at_verb? - 1;
            out[at] = "vars".to_string();
        }
        // `history` → `history log`.
        ("history", None) => out.insert(at_group + 1, "log".to_string()),
        // A verb the group has is never rewritten.
        (_, Some(verb)) if !verbs_of(canonical).iter().any(|known| known == verb) => {
            out[at_verb?] = verb_for(canonical, verb)?.to_string();
        }
        _ => return None,
    }
    let words: Vec<&str> = positionals.iter().map(String::as_str).collect();
    let mut shown = crate::args::parse_args(&out).ok()?.positionals;
    shown.truncate(words.len().clamp(2, 3));
    Some((out, format!("bifurc {}", shown.join(" "))))
}

/// The verbs `group --help` lists: the first word of each line indented by two spaces.
fn verbs_of(group: &str) -> Vec<String> {
    let Some(text) = group_usage(group) else { return Vec::new() };
    let mut verbs: Vec<String> = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("  ") else { continue };
        let word: String = rest.chars().take_while(|c| c.is_ascii_lowercase() || *c == '-').collect();
        if !word.is_empty() && !rest.starts_with(' ') && !verbs.contains(&word) {
            verbs.push(word);
        }
    }
    verbs
}

/// The number of single-letter edits between `a` and `b`.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut previous = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let here = row[j + 1];
            row[j + 1] = (previous + usize::from(ca != *cb)).min(row[j] + 1).min(row[j + 1] + 1);
            previous = here;
        }
    }
    row[b.len()]
}

/// The candidate closest to `wanted`: one it starts, or one at most two edits away.
fn closest<'c>(wanted: &str, candidates: impl IntoIterator<Item = &'c str>) -> Option<&'c str> {
    candidates
        .into_iter()
        .filter_map(|c| {
            let d = if c.starts_with(wanted) && wanted.len() >= 2 { 0 } else { distance(wanted, c) };
            (d <= 2 && d < c.len()).then_some((d, c))
        })
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| c)
}

/// `; did you mean "bifurc mocks serve"?` for an unknown verb, or nothing.
pub fn verb_hint(group: &str, verb: &str) -> String {
    let verbs = verbs_of(group);
    match closest(verb, verbs.iter().map(String::as_str)) {
        Some(verb) => format!("; did you mean \"bifurc {group} {verb}\"?"),
        None => String::new(),
    }
}

/// The group an unknown `group` is closest to.
pub fn group_hint(group: &str) -> Option<&'static str> {
    closest(group, GROUPS.iter().copied())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rewritten(line: &str) -> Option<(String, String)> {
        let argv: Vec<String> = line.split(' ').map(str::to_string).collect();
        let positionals = crate::args::parse_args(&argv).unwrap().positionals;
        rewrite(&argv, &positionals).map(|(out, note)| (out.join(" "), note))
    }

    #[test]
    fn guesses_run_as_what_they_mean_and_the_rest_are_left_alone() {
        assert_eq!(rewritten("session vars list --session a").unwrap().0, "vars list --session a");
        assert_eq!(rewritten("history").unwrap().0, "history log");
        assert_eq!(
            rewritten("-w shop env get dev").unwrap(),
            ("-w shop env show dev".into(), "bifurc env show dev".into())
        );
        assert_eq!(rewritten("requests run Login --env dev").unwrap().0, "requests send Login --env dev");
        assert_eq!(rewritten("env select staging").unwrap().0, "env use staging");
        assert!(rewritten("requests send Login").is_none());
        assert!(rewritten("env show dev").is_none());
    }

    #[test]
    fn an_unknown_verb_or_group_names_the_closest() {
        assert_eq!(verb_hint("mocks", "serv"), "; did you mean \"bifurc mocks serve\"?");
        assert_eq!(verb_hint("requests", "sned"), "; did you mean \"bifurc requests send\"?");
        assert_eq!(verb_hint("requests", "frobnicate"), "");
        assert_eq!(group_hint("mock-server"), None);
        assert_eq!(group_hint("reqests"), Some("requests"));
        assert_eq!(group_hint("cookie-jar"), None);
    }
}
