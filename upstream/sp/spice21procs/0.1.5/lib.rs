#[derive(Clone, PartialEq, prost::Message, spice21procs::SpProto)]
pub struct Device {
    #[prost(string, tag = "1")]
    pub name: String,
}

pub fn accepts_spice_message<T: spice21int::SpProto>(message: T) -> T {
    message
}

pub fn device(name: String) -> Device {
    accepts_spice_message(Device { name })
}
