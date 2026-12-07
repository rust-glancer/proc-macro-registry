use derive_more::Constructor as Make;

#[derive(Make, derive_more::Display, derive_more::Debug)]
#[display("{value}")]
pub struct Packet { value: u16 }

#[derive(derive_more::From)]
pub enum Event { Number(u16), Text(String) }

pub const PACKET: Packet = Packet::new(1);
pub fn conversion() -> Event { 1u16.into() }
