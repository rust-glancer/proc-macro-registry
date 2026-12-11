use nest_struct::nest_struct;

#[nest_struct]
#[derive(Clone)]
pub struct Config {
    pub id: u32,
    pub remote: Remote! { pub port: u16 },
    pub status: Status! { Idle, Ready },
}

#[nest_struct]
pub struct Record {
    pub endpoint: nest! { pub struct Endpoint { pub port: u32 } },
    pub health: nest! { pub enum Health { Good, Bad } },
}

#[nest_struct]
pub enum Message {
    Request(Request! { pub id: u32 }, usize),
    Reply { state: State! { Good, Bad } },
    Idle,
}
