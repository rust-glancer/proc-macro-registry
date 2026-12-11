use osal_rs_serde::{Deserialize, Serialize, from_bytes, to_bytes};

#[derive(Serialize, Deserialize)]
pub struct Sensor {
    pub temperature: i16,
    pub pressure: u32,
}

#[derive(Serialize, Deserialize)]
pub struct Color(pub u8, pub u8, pub u8, pub u8);

#[derive(Serialize, Deserialize)]
pub struct Marker;

pub fn decode(bytes: &[u8]) -> Sensor {
    from_bytes(bytes).expect("sensor bytes")
}

pub fn encode(sensor: &Sensor, buffer: &mut [u8]) -> usize {
    to_bytes(sensor, buffer).expect("sensor fits")
}
