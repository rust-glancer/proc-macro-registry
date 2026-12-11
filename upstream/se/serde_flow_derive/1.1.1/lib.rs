#[derive(serde_flow::Flow)]
#[flow(variant = 3, bytes)]
pub struct Record {
    pub id: u32,
}
