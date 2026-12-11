use astarte_device_sdk::{FromEvent, IntoAstarteObject};

#[derive(IntoAstarteObject)]
pub struct Reading {
    #[astarte_object(rename = "counter", required = false)]
    pub samples: Option<i32>,
    #[astarte_object(fallible)]
    pub volts: f64,
}

#[derive(FromEvent)]
#[from_event(interface = "com.example.Sensor")]
pub enum SensorEvent {
    #[mapping(endpoint = "/samples")]
    Samples(i32),
}

#[derive(FromEvent)]
#[from_event(
    interface = "com.example.Sensor",
    path = "/sensor",
    aggregation = "object"
)]
pub struct SensorObject {
    pub samples: i32,
}
