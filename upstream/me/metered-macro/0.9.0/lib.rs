#[derive(Default)]
pub struct Service {
    stats: ServiceMetrics,
}

#[metered::metered(registry = ServiceMetrics, registry_expr = self.stats)]
impl Service {
    #[measure(::metered::HitCount)]
    pub fn work(&self) {}
}

#[metered::error_count(name = ServiceErrorCount, visibility = pub, skip_cleared = true)]
#[derive(Debug)]
pub enum ServiceError {
    Missing,
}

impl std::fmt::Display for ServiceError {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        fmt.write_str("missing")
    }
}

impl std::error::Error for ServiceError {}
