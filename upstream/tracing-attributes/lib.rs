pub struct Request;

#[tracing::instrument(skip(request))]
pub fn handle(request: &Request) -> &Request { request }

pub struct Document { pub uri: String }

#[tracing::instrument(level = "info", skip_all, fields(rg.uri = %document.uri.as_str()))]
pub fn record_uri(document: &Document) -> &str { document.uri.as_str() }
