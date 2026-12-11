use swarm_bot_packets::types::VarInt;
use swarm_bot_packets::write::{ByteWritable, ByteWriter};
use swarm_bot_packets::{
    AdtReadable, AdtWritable, EnumReadable, EnumWritable, Packet, Readable, Writable,
};

#[derive(Packet, Readable, Writable)]
#[packet(2, Status)]
pub struct Ping {
    pub value: u8,
    pub active: bool,
}

#[derive(EnumReadable, EnumWritable)]
pub enum Mode {
    First,
    Second,
}

#[derive(AdtReadable, AdtWritable)]
pub enum Message {
    Number { value: u8 },
    Flag { active: bool },
}
