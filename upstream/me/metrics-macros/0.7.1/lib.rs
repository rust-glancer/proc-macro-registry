pub fn register() -> metrics::Counter {
    metrics::register_counter!("observations", "source" => "example")
}

pub fn record(value: f64) {
    metrics::describe_histogram!("distribution", metrics::Unit::Count, "The observations");
    metrics::histogram!("distribution", value);
}
