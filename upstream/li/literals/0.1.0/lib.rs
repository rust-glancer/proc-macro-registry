#[literals::literal("ready")]
pub struct Ready;

#[literals::literal(4.5)]
pub struct Threshold;

pub fn parse(value: &str) -> serde_json::Result<Ready> {
    serde_json::from_str(value)
}

pub fn make_visitor() -> ReadyVisitor {
    ReadyVisitor
}

pub fn serialize_threshold(value: &Threshold) -> serde_json::Result<String> {
    serde_json::to_string(value)
}
