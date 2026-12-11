#[enser::enser]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub enum Flag {
    Ready,
    Busy,
}
