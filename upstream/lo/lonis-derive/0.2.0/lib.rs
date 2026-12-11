#[derive(lonis_schema::LonisCapabilities)]
#[lonis(tool_id = "demo:catalog:search")]
pub struct Search;

#[derive(Debug, lonis_schema::BlockPayload)]
#[lonis_payload(namespace = "catalog")]
pub enum Event {
    Match { label: String },
    Ready,
}
