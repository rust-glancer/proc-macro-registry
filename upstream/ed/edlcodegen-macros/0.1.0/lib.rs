mod wire {
    pub struct Metrics {
        pub count: u32,
        pub coords: Vec<u8>,
    }

    pub struct Mode(pub u32);
}

#[derive(edlcodegen_macros::EdlDerive)]
#[target_struct(wire::Metrics)]
pub struct Metrics {
    pub count: u32,
    pub coords: [u8; 4],
}

#[derive(edlcodegen_macros::EdlDerive)]
#[target_enum(wire::Mode)]
pub enum Mode {
    Idle = 1,
    Active = 7,
}

pub fn roundtrip(metrics: Metrics, mode: Mode) -> (Metrics, Mode) {
    (
        wire::Metrics::from(metrics).into(),
        wire::Mode::from(mode).into(),
    )
}
