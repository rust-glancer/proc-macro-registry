use std::sync::Arc;

use iroh_metrics::{Counter, EncodeLabelSet, EncodeLabelValue, MetricsGroup, MetricsGroupSet};

#[derive(iroh_metrics::iterable::Iterable)]
pub struct Other {
    pub count: Counter,
}

#[derive(Debug, MetricsGroup)]
#[metrics(name = "session", default)]
pub struct Counters {
    #[default(Counter::default())]
    pub sent: Counter,
}

#[derive(MetricsGroupSet)]
pub struct All {
    pub session: Arc<Counters>,
}

#[derive(Clone, Eq, Hash, PartialEq, EncodeLabelSet)]
pub struct Labels {
    #[label(name = "request")]
    pub req: String,
    #[label(skip)]
    pub unused: u32,
    pub code: u16,
}

#[derive(EncodeLabelValue)]
pub enum Status {
    #[label(name = "success")]
    Ok,
    Timeout,
}

pub fn names(all: &All) -> Vec<&'static str> {
    all.groups().map(MetricsGroup::name).collect()
}
