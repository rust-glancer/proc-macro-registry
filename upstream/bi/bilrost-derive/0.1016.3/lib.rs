#[derive(bilrost::Message, bilrost::Schema)]
pub struct Event {
    pub value: u32,
}

#[derive(bilrost::Enumeration)]
pub enum Mode {
    Idle = 0,
    Running = 3,
}

#[derive(bilrost::Oneof)]
pub enum Item {
    Empty,
    #[bilrost(3)]
    First(u32),
    #[bilrost(1)]
    Earlier(String),
}
