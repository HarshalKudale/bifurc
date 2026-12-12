//! Full jq (through jaq) for what [`crate::select`]'s small subset does not read, such as
//! `[.items[] | select(.status == "open")] | length`.

use jaq_core::{
    Compiler, Ctx, Vars, data,
    load::{Arena, File, Loader},
    unwrap_valr,
};
use jaq_json::Val;
use serde_json::Value;

/// jq's `@csv` and `@tsv`, which jaq leaves out.
const FORMATS: &str = r#"
def @csv: map(if type == "string" then "\"" + (split("\"") | join("\"\"")) + "\"" elif . == null then "" else tojson end) | join(",");
def @tsv: map(if type == "string" then split("\\") | join("\\\\") | split("\t") | join("\\t") | split("\n") | join("\\n") | split("\r") | join("\\r") elif . == null then "" else tojson end) | join("\t");
"#;

/// Every output of the jq `filter` run on `value`.
pub fn run(value: &Value, filter: &str) -> Result<Vec<Value>, String> {
    let formats = jaq_core::load::parse(FORMATS, |p| p.defs()).expect("the @csv and @tsv definitions parse");
    let defs = jaq_core::defs().chain(jaq_std::defs()).chain(jaq_json::defs()).chain(formats);
    let funs = jaq_core::funs().chain(jaq_std::funs()).chain(jaq_json::funs());
    let loader = Loader::new(defs);
    let arena = Arena::default();
    let modules =
        loader.load(&arena, File { code: filter, path: () }).map_err(|_| format!("'{filter}' is not a jq filter"))?;
    let filter_ = Compiler::default()
        .with_funs(funs)
        .compile(modules)
        .map_err(|_| format!("'{filter}' is not a jq filter (an unknown function or variable?)"))?;
    let input = jaq_json::read::parse_single(value.to_string().as_bytes()).map_err(|e| e.to_string())?;
    let ctx = Ctx::<data::JustLut<Val>>::new(&filter_.lut, Vars::new([]));
    let mut out = Vec::new();
    for item in filter_.id.run((ctx, input)).map(unwrap_valr) {
        let item = item.map_err(|e| format!("jq: {e}"))?;
        out.push(serde_json::from_str(&item.to_string()).map_err(|e| format!("jq output: {e}"))?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn jq_filters_run_on_the_body() {
        let body =
            json!({"items": [{"id": 1, "status": "open"}, {"id": 2, "status": "done"}, {"id": 3, "status": "open"}]});
        assert_eq!(run(&body, r#"[.items[] | select(.status == "open")] | length"#).unwrap(), [json!(2)]);
        assert_eq!(run(&body, r#".items | map(.id) | add"#).unwrap(), [json!(6)]);
        assert_eq!(run(&body, r#".items[] | select(.id > 1) | .status"#).unwrap(), [json!("done"), json!("open")]);
        assert!(run(&body, ".items[").unwrap_err().contains("not a jq filter"));
        assert_eq!(run(&body, r#"[.items[0].id, .items[0].status] | @tsv"#).unwrap(), [json!("1\topen")]);
        assert_eq!(run(&json!(["a\tb", null, "say \"hi\""]), "@tsv").unwrap(), [json!("a\\tb\t\tsay \"hi\"")]);
        assert_eq!(run(&json!(["say \"hi\"", 2, null]), "@csv").unwrap(), [json!("\"say \"\"hi\"\"\",2,")]);
        assert_eq!(run(&body, ".items[0] | @json").unwrap(), [json!(r#"{"id":1,"status":"open"}"#)]);
        assert!(run(&body, "nosuchfn").unwrap_err().contains("not a jq filter"));
    }
}
