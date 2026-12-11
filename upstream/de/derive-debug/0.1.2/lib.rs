#[derive(derive_debug::Dbg)]
#[dbg(alias = "Message")]
pub struct Event {
    #[dbg(skip)]
    pub token: String,
    #[dbg(alias = "event_id", fmt = "{:x}")]
    pub id: u64,
    #[dbg(placeholder = "...")]
    pub details: Vec<u8>,
}

#[derive(derive_debug::Dbg)]
pub enum State {
    #[dbg(alias = "Up")]
    Running,
    Stopped,
}

#[derive(derive_debug::Dbg)]
#[dbg(alias = "Ready")]
pub struct Idle;
