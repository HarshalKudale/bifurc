//! Mock URL patterns with path parameters, and answers that quote the request.
//!
//! A plain (non-regex) pattern may name path segments: `:id`, `{id}`, `*` (one segment) or `**` (the rest of
//! the path), as in `/api/notifications/:id/read`. A pattern without a query matches whatever query the
//! request has; one with a query needs each of its `name=value` pairs (a value may be `:name` too). A regex
//! pattern is tried against the whole URL and against its path and query alone, so `^/api/x$` works; its named
//! groups (`(?<id>\d+)`) become parameters.
//!
//! A fully mocked answer's body and header values may quote the request: `{{path.id}}`, `{{query.page}}`,
//! `{{header.x-request-id}}`, `{{body}}`, `{{body.user.name}}` (`{{body.items.0.id}}` for a list),
//! `{{method}}` and `{{url}}`. A name the request does not have is left empty.

use std::sync::LazyLock;

use regress::Regex;
use serde_json::Value;

use super::ResolvedMockResponse;
use crate::{kernel::traffic::Headers, utils::content_type::is_text_content_type};

/// Parameters a pattern picked out of a URL, in the order the pattern names them.
pub type Params = Vec<(String, String)>;

/// `(origin, path, query)` of a URL or pattern: `origin` is `scheme://host[:port]` when there is one.
fn split(url: &str) -> (Option<&str>, &str, Option<&str>) {
    let (origin, rest) = match url.split_once("://") {
        Some((scheme, after)) => {
            let at = after.find('/').map_or(url.len(), |i| scheme.len() + 3 + i);
            (Some(&url[..at]), &url[at..])
        }
        None => (None, url),
    };
    let rest = rest.split('#').next().unwrap_or(rest);
    match rest.split_once('?') {
        Some((path, query)) => (origin, path, Some(query)),
        None => (origin, rest, None),
    }
}

/// The name a segment captures: `:id` or `{id}`.
fn param_name(segment: &str) -> Option<&str> {
    let name = segment.strip_prefix(':').or_else(|| segment.strip_prefix('{').and_then(|s| s.strip_suffix('}')))?;
    let valid = !name.is_empty()
        && name.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    valid.then_some(name)
}

/// Whether `path` fits the pattern's segments, collecting what the named ones capture.
fn segments_match(pattern: &str, path: &str, params: &mut Params) -> bool {
    let wanted: Vec<&str> = pattern.trim_end_matches('/').split('/').collect();
    let got: Vec<&str> = path.trim_end_matches('/').split('/').collect();
    let mut i = 0;
    while i < wanted.len() {
        let segment = wanted[i];
        if segment == "**" {
            params.push(("**".to_string(), got.get(i..).map(|rest| rest.join("/")).unwrap_or_default()));
            return true;
        }
        let Some(value) = got.get(i) else { return false };
        if segment == "*" {
            if value.is_empty() {
                return false;
            }
        } else if let Some(name) = param_name(segment) {
            if value.is_empty() {
                return false;
            }
            params.push((name.to_string(), percent_decode(value)));
        } else if segment != *value {
            return false;
        }
        i += 1;
    }
    got.len() == wanted.len()
}

fn query_pairs(query: &str) -> Vec<(String, String)> {
    url::form_urlencoded::parse(query.as_bytes()).map(|(k, v)| (k.into_owned(), v.into_owned())).collect()
}

fn percent_decode(text: &str) -> String {
    percent_encoding::percent_decode_str(text).decode_utf8_lossy().into_owned()
}

/// The parameters a plain `pattern` takes from `url`, or `None` when it does not match. With `any_origin` a
/// pattern's scheme and host are not compared (the local mock server, where requests have no real host).
pub fn plain_params(pattern: &str, url: &str, any_origin: bool) -> Option<Params> {
    let (p_origin, p_path, p_query) = split(pattern);
    let (u_origin, u_path, u_query) = split(url);
    if !any_origin
        && let Some(p_origin) = p_origin
        && !u_origin.is_some_and(|u| u.eq_ignore_ascii_case(p_origin))
    {
        return None;
    }
    let mut params = Params::new();
    let p_path = if p_path.is_empty() { "/" } else { p_path };
    let u_path = if u_path.is_empty() { "/" } else { u_path };
    if !segments_match(p_path, u_path, &mut params) {
        return None;
    }
    if let Some(p_query) = p_query.filter(|q| !q.is_empty()) {
        let got = query_pairs(u_query.unwrap_or(""));
        for (key, value) in query_pairs(p_query) {
            let (_, actual) = got.iter().find(|(k, _)| *k == key)?;
            match param_name(&value) {
                Some(name) => params.push((name.to_string(), actual.clone())),
                None if value == "*" => {}
                None if *actual == value => {}
                None => return None,
            }
        }
    }
    Some(params)
}

/// The parameters a regex `pattern` takes from `url` (its named groups), or `None` when it finds no match in
/// the whole URL nor in its path and query.
pub fn regex_params(pattern: &str, url: &str) -> Option<Params> {
    let re = crate::utils::regex::compiled(pattern)?;
    let (_, path, query) = split(url);
    let path_and_query = match query {
        Some(q) => format!("{path}?{q}"),
        None => path.to_string(),
    };
    for text in [url, path_and_query.as_str(), path] {
        if let Some(found) = re.find(text) {
            let params = found
                .named_groups()
                .filter_map(|(name, range)| Some((name.to_string(), percent_decode(&text[range?]))))
                .collect();
            return Some(params);
        }
    }
    None
}

/// What a fully mocked answer may quote from the request it answers.
pub struct MockRequest<'a> {
    pub method: &'a str,
    pub url: &'a str,
    pub headers: &'a Headers,
    pub body: &'a [u8],
    pub params: Params,
}

impl MockRequest<'_> {
    fn lookup(&self, scope: &str, key: Option<&str>) -> Option<String> {
        match (scope, key) {
            ("method", None) => Some(self.method.to_string()),
            ("url", None) => Some(self.url.to_string()),
            ("body", None) => Some(String::from_utf8_lossy(self.body).into_owned()),
            ("path", Some(key)) => self.params.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()),
            ("query", Some(key)) => {
                let (_, _, query) = split(self.url);
                query_pairs(query.unwrap_or("")).into_iter().find(|(k, _)| k == key).map(|(_, v)| v)
            }
            ("header", Some(key)) => {
                self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v.clone())
            }
            ("body", Some(key)) => {
                let mut at: Value = serde_json::from_slice(self.body).ok()?;
                for part in key.split('.') {
                    at = match at {
                        Value::Object(mut map) => map.remove(part)?,
                        Value::Array(mut list) => {
                            let index: usize = part.parse().ok()?;
                            (index < list.len()).then(|| list.swap_remove(index))?
                        }
                        _ => return None,
                    };
                }
                Some(match at {
                    Value::String(text) => text,
                    other => other.to_string(),
                })
            }
            _ => None,
        }
    }

    /// `text` with every `{{path.x}}`, `{{query.x}}`, `{{header.x}}`, `{{body}}`, `{{body.x.y}}`, `{{method}}`
    /// and `{{url}}` filled in; in JSON, a quoted value is escaped so the body stays valid.
    pub fn fill(&self, text: &str, json: bool) -> String {
        static PATTERN: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"\{\{\s*(path|query|header|body|method|url)(?:\.([A-Za-z0-9_\-.]+))?\s*\}\}")
                .expect("a valid pattern")
        });
        if !text.contains("{{") {
            return text.to_string();
        }
        let mut out = String::with_capacity(text.len());
        let mut last = 0;
        for found in PATTERN.find_iter(text) {
            out.push_str(&text[last..found.start()]);
            let scope = found.group(1).map(|r| &text[r]).unwrap_or("");
            let key = found.group(2).map(|r| &text[r]);
            match self.lookup(scope, key) {
                Some(value) if json && inside_string(text, found.start()) => {
                    let quoted = Value::String(value).to_string();
                    out.push_str(&quoted[1..quoted.len() - 1]);
                }
                Some(value) => out.push_str(&value),
                None => {}
            }
            last = found.end();
        }
        out.push_str(&text[last..]);
        out
    }
}

/// Whether byte `at` of a JSON text sits inside a string literal.
fn inside_string(text: &str, at: usize) -> bool {
    let mut inside = false;
    let mut escaped = false;
    for byte in text.as_bytes()[..at].iter() {
        match (*byte, escaped) {
            (_, true) => escaped = false,
            (b'\\', false) => escaped = inside,
            (b'"', false) => inside = !inside,
            _ => {}
        }
    }
    inside
}

/// A fully mocked answer with what it quotes from `request` filled in.
pub fn fill_response(response: &mut ResolvedMockResponse, request: &MockRequest) {
    let content_type = response
        .headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
        .map(|(_, v)| v.to_ascii_lowercase())
        .unwrap_or_default();
    if !content_type.is_empty() && !is_text_content_type(&content_type) && !content_type.contains("json") {
        return;
    }
    for (name, value) in response.headers.iter_mut() {
        if !name.eq_ignore_ascii_case("content-length") {
            *value = request.fill(value, false);
        }
    }
    if let Ok(body) = std::str::from_utf8(&response.body)
        && body.contains("{{")
    {
        response.body = request.fill(body, content_type.contains("json")).into_bytes();
        response.headers.insert("content-length".to_string(), response.body.len().to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_patterns_take_path_parameters_and_ignore_an_unasked_query() {
        let p = |pattern, url| plain_params(pattern, url, false);
        assert_eq!(p("/api/n/:id/read", "/api/n/zz9/read"), Some(vec![("id".into(), "zz9".into())]));
        assert_eq!(p("/api/n/{id}/read", "/api/n/a%20b/read"), Some(vec![("id".into(), "a b".into())]));
        assert_eq!(p("/api/n/:id/read", "/api/n//read"), None);
        assert_eq!(p("/api/n/:id/read", "/api/n/1/read/x"), None);
        assert_eq!(p("/api/n/*/read", "/api/n/1/read"), Some(vec![]));
        assert_eq!(p("/files/**", "/files/a/b/c.txt"), Some(vec![("**".into(), "a/b/c.txt".into())]));
        assert_eq!(p("/api/n", "/api/n?page=2"), Some(vec![]));
        assert_eq!(p("/api/n/", "/api/n"), Some(vec![]));
        assert_eq!(p("/api/n?page=:page", "/api/n?page=2&x=1"), Some(vec![("page".into(), "2".into())]));
        assert_eq!(p("/api/n?page=2", "/api/n?page=3"), None);
        assert_eq!(p("/api/n?page=2", "/api/n"), None);
    }

    #[test]
    fn an_origin_in_a_plain_pattern_counts_unless_any_origin() {
        assert!(plain_params("http://a.test/x/:id", "http://a.test/x/1", false).is_some());
        assert!(plain_params("http://a.test/x/:id", "http://b.test/x/1", false).is_none());
        assert!(plain_params("http://a.test/x/:id", "http://b.test/x/1", true).is_some());
        assert!(plain_params("http://a.test:8080/x", "http://a.test:8080/x?y=1", false).is_some());
        assert!(plain_params("/x/:id", "http://any.test/x/1", false).is_some());
    }

    #[test]
    fn regex_patterns_match_the_path_alone_and_name_groups() {
        assert_eq!(
            regex_params(r"^/api/n/(?<id>[^/]+)/read$", "http://h:1/api/n/7/read"),
            Some(vec![("id".into(), "7".into())])
        );
        assert_eq!(regex_params(r"^http://h:1/api/n/\d+$", "http://h:1/api/n/7"), Some(vec![]));
        assert_eq!(regex_params(r"^/api/x$", "http://h:1/api/y"), None);
        assert_eq!(regex_params(r"^/api/n\?page=\d$", "http://h/api/n?page=2"), Some(vec![]));
    }

    #[test]
    fn a_body_quotes_the_request_and_stays_valid_json() {
        let mut headers = Headers::new();
        headers.insert("X-Request-Id".into(), "r-1".into());
        let request = MockRequest {
            method: "POST",
            url: "http://h/api/n/a\"b/read?page=2",
            headers: &headers,
            body: br#"{"user":{"name":"Ann"},"items":[{"id":5}],"ok":true}"#,
            params: vec![("id".into(), "a\"b".into())],
        };
        let filled = request.fill(
            r#"{"id":"{{path.id}}","read":true,"page":{{query.page}},"rid":"{{header.x-request-id}}","who":"{{body.user.name}}","first":{{body.items.0.id}},"m":"{{method}}","none":"{{query.nope}}"}"#,
            true,
        );
        let parsed: Value = serde_json::from_str(&filled).expect(&filled);
        assert_eq!(parsed["id"], "a\"b");
        assert_eq!(parsed["page"], 2);
        assert_eq!(parsed["rid"], "r-1");
        assert_eq!(parsed["who"], "Ann");
        assert_eq!(parsed["first"], 5);
        assert_eq!(parsed["m"], "POST");
        assert_eq!(parsed["none"], "");
        assert_eq!(request.fill("{{body}}", false), r#"{"user":{"name":"Ann"},"items":[{"id":5}],"ok":true}"#);
        assert_eq!(request.fill("{{baseUrl}} {{other.x}}", false), "{{baseUrl}} {{other.x}}");
    }

    #[test]
    fn fill_response_updates_the_length() {
        let headers = Headers::new();
        let request = MockRequest {
            method: "GET",
            url: "/x/42",
            headers: &headers,
            body: b"",
            params: vec![("id".into(), "42".into())],
        };
        let mut response = ResolvedMockResponse {
            status: 200,
            headers: [("content-type".to_string(), "application/json".to_string())].into_iter().collect(),
            body: br#"{"id":"{{path.id}}"}"#.to_vec(),
            delay_ms: 0,
        };
        fill_response(&mut response, &request);
        assert_eq!(response.body, br#"{"id":"42"}"#);
        assert_eq!(response.headers["content-length"], "11");
    }
}
