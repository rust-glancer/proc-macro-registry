use fast_telemetry::{Counter, DeriveLabel, ExportMetrics, GaugeF64};

#[derive(Debug, Clone, Copy, DeriveLabel)]
#[label_name = "http_method"]
pub enum Method {
    #[label = "GET"]
    Get,
    #[label = "POST"]
    Post,
}

#[derive(ExportMetrics)]
#[metric_prefix = "service"]
pub struct Metrics {
    #[help = "Calls"]
    pub calls: Counter,
    pub rate: GaugeF64,
}

pub fn export(metrics: &Metrics, output: &mut String, state: &mut MetricsDogStatsDState) {
    metrics.export_prometheus(output);
    metrics.export_dogstatsd_delta(output, &[], state);
}
