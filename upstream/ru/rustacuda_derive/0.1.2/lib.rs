use rustacuda_derive::DeviceCopy;

#[derive(Clone, Copy, DeviceCopy)]
pub struct Point {
    pub coordinates: [f32; 3],
    pub id: u16,
}

#[derive(Clone, Copy, DeviceCopy)]
pub enum Packet<T> {
    Empty,
    Value(T),
}

pub fn accepts_device_values<T: rustacuda_core::DeviceCopy>(_: T) {}

#[derive(Clone, Copy, DeviceCopy)]
pub struct Pair<A, B> {
    pub first: A,
    pub second: B,
}
