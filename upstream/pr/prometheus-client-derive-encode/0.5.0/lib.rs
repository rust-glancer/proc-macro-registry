use prometheus_client::encoding::{EncodeLabelSet, EncodeLabelValue, text::encode};
use prometheus_client::metrics::{counter::Counter, family::Family};
use prometheus_client::registry::Registry;

#[derive(Clone, Debug, Eq, Hash, PartialEq, EncodeLabelValue)]
enum Method {
    Get,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, EncodeLabelSet)]
struct ServerLabels {
    server: String,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, EncodeLabelSet)]
struct RequestLabels {
    method: Method,
    #[prometheus(flatten)]
    shared: ServerLabels,
}

pub fn encode_requests() -> Result<String, core::fmt::Error> {
    let mut registry = Registry::default();
    let requests = Family::<RequestLabels, Counter>::default();
    registry.register("requests", "HTTP requests", requests.clone());
    requests
        .get_or_create(&RequestLabels {
            method: Method::Get,
            shared: ServerLabels {
                server: String::from("api"),
            },
        })
        .inc();
    let mut output = String::new();
    encode(&mut output, &registry)?;
    Ok(output)
}
