pub struct Request;

#[tracing::instrument(skip(request))]
pub fn handle(request: &Request) -> &Request { request }
