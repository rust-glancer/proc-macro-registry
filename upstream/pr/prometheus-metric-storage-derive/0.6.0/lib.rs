use prometheus_metric_storage::{Counter, MetricStorage, Registry, Result, StorageRegistry};

#[derive(MetricStorage)]
#[metric(subsystem = "web")]
pub struct Metrics {
    #[metric(name = "request_total", help = "Requests")]
    pub requests: Counter,
}

#[derive(MetricStorage)]
#[metric(labels("route", "region"))]
pub struct Labelled {
    #[metric(help = "Requests per route")]
    pub requests: Counter,
}

pub fn storages<'a>(
    registry: &Registry,
    storage: &'a StorageRegistry,
) -> Result<(Metrics, &'a Labelled)> {
    Ok((
        Metrics::new(registry)?,
        Labelled::instance(storage, "/status", "local")?,
    ))
}
