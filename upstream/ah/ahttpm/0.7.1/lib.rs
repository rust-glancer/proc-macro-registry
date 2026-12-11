use ahttpm::{akari_json, akari_render, object, reg};
use hotaru::Value;
use std::collections::HashMap;

fn json_response(value: Value) -> Value {
    value
}

fn template_response(
    path: &str,
    context: HashMap<String, Value>,
) -> (&str, HashMap<String, Value>) {
    (path, context)
}

pub fn record(count: i64) -> Value {
    object!({count: count})
}

pub fn json(count: i64) -> Value {
    akari_json!({count: count})
}

pub fn template(count: i64) -> (&'static str, HashMap<String, Value>) {
    akari_render!("summary.html", count = count)
}

enum PathPattern {
    LitUrl(String),
}

struct HttpReqCtx;
struct Registration;

impl Registration {
    fn reg_from<C>(&self, segments: &[PathPattern]) -> usize {
        let _ = std::marker::PhantomData::<C>;
        segments
            .iter()
            .map(|PathPattern::LitUrl(segment)| segment.len())
            .sum()
    }
}

pub fn registration() -> usize {
    let app = Registration;
    reg!(app, "api", "status")
}
