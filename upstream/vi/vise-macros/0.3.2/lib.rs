use vise::{register, Counter, EncodeLabelSet, EncodeLabelValue, Global, Metrics};

#[derive(Debug, Metrics)]
#[metrics(prefix = "query")]
pub struct QueryMetrics {
    pub requests: Counter,
}

#[register]
pub static METRICS: Global<QueryMetrics> = Global::new();

#[derive(Debug, EncodeLabelValue)]
#[metrics(rename_all = "lowercase")]
pub enum State {
    Pending,
    #[metrics(name = "done")]
    Complete,
}

#[derive(Debug, EncodeLabelSet)]
pub struct Labels {
    #[metrics(skip = String::is_empty)]
    name: String,
    result: Option<u32>,
}
