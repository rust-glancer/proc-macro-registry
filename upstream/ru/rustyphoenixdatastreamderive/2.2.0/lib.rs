use rustyphoenixdatastream::{
    DataFromInt, DataStream, DataStreamIter, DataStreamIterMut, DataToInt,
};
use rustyphoenixdatastreamderive::PhoenixDataStream;
use std::fs::File;

#[derive(PhoenixDataStream)]
pub struct Packet {
    pub counter: u32,
}

pub fn size(packet: &Packet) -> usize {
    packet.get_size()
}

#[derive(PhoenixDataStream)]
pub enum State {
    Ready = 3,
    Paused = 8,
    Done = 20,
}

pub fn state_round_trip(state: State) -> State {
    State::from_int(state.to_int())
}
