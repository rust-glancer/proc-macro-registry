use metriken::{Counter, metric};

#[metric(formatter = metriken::default_formatter, name = "request.count")]
pub static REQUESTS: Counter = Counter::new();
