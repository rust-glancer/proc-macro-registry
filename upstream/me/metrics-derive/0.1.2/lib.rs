use metrics::Counter;
use metrics_derive::Metrics;

const TEAM: &str = "editor";

#[derive(Metrics)]
#[metrics(scope = "fixed", labels = [("team", TEAM)])]
pub struct Fixed {
    #[metric(rename = "started", describe = "Number of requests started")]
    pub requests: Counter,
    #[metric(skip)]
    pub state: u32,
}

#[derive(Metrics)]
#[metrics(dynamic = true)]
pub struct Dynamic {
    /// Requests handled.
    pub requests: Counter,
}

pub fn start() -> (Fixed, Dynamic) {
    let fixed = Fixed::default();
    let dynamic = Dynamic::new_with_labels("api", &[("source", "editor")]);
    Fixed::force_describe();
    Dynamic::describe("api");
    (fixed, dynamic)
}
