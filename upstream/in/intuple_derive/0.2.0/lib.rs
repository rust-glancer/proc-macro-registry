use intuple::{Intuple, IntupleEnum, IntupleEnumRef, IntupleRef};

#[derive(Intuple)]
pub struct Record {
    pub id: u8,
    pub label: String,
}

#[derive(IntupleEnum)]
pub enum Packet {
    Empty,
    Data { code: u16, label: String },
}
