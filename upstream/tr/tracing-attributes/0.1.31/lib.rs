pub struct Request;

#[tracing::instrument(skip(request))]
pub fn handle(request: &Request) -> &Request {
    request
}

pub struct Document {
    pub uri: String,
}

#[tracing::instrument(level = "info", skip_all, fields(empty.label, %label.value = supplied, rg.uri = %document.uri.as_str()))]
pub fn record_uri(document: &Document, supplied: u8) -> &str {
    document.uri.as_str()
}

const SPAN_NAME: &str = "load";
const TARGET: &str = "registry_witness";

#[tracing::instrument(
    skip_all,
    name = SPAN_NAME,
    level = tracing::Level::DEBUG,
    parent = origin.id(),
    follows_from = linked.iter().cloned(),
    target = TARGET,
    ret(Display, level = tracing::Level::TRACE),
    err(level = "warn", Debug),
)]
pub fn run(origin: &tracing::Span, linked: Vec<tracing::Id>) -> Result<usize, String> {
    Ok(linked.len())
}

const REQUEST_FIELD: &str = "request";

#[tracing::instrument(skip_all, fields({ REQUEST_FIELD } = %id, service.id = id))]
pub fn trace_request(id: usize) -> usize {
    id
}
