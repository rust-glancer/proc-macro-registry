use roplat::native_message::NativeLayout;
use roplat::type_binding::{CppLang, TypeBinding};
use roplat::{NativeMessage, node, roplat_msg};

#[derive(NativeMessage)]
#[repr(C)]
pub struct Sample<T> {
    pub count: u32,
    pub value: T,
}

#[roplat_msg(version = 4)]
#[repr(C)]
pub struct Packet {
    pub count: u32,
}

#[roplat_msg(lang = "cpp")]
pub struct Handle;

#[node]
pub struct Sensor {
    #[param]
    pub rate: u32,
    #[state(record)]
    count: u32,
    #[resource]
    handle: u32,
    ordinary: bool,
}

pub async fn sensor(rate: u32) -> roplat::RoplatResult<Sensor> {
    Sensor::__system_new(false, 1, __SensorParams { rate }).await
}

pub fn layout() -> NativeLayout {
    Sample::<u16>::LAYOUT
}

pub fn message_metadata() -> (u16, &'static str, &'static str) {
    (
        Packet::MSG_VERSION,
        Packet::C_HEADER,
        <Handle as TypeBinding<CppLang>>::target_type_name(),
    )
}
