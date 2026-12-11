use ts_rs_forge::TS;

const TYPE_NAME: &str = "WireMessage";

/// A message exported to clients.
#[derive(TS)]
#[ts(rename = TYPE_NAME)]
pub struct Message {
    pub id: u32,
    #[ts(as = "Option<String>", optional)]
    pub label: Option<String>,
    #[ts(skip)]
    pub revision: usize,
}

#[derive(TS)]
pub enum Status {
    Waiting,
    Ready,
}

pub fn declarations() -> (String, String) {
    (Message::decl(), Status::inline())
}
