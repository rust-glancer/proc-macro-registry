use portable_atomic_enum::atomic_enum;

#[atomic_enum]
#[derive(Debug)]
pub enum State {
    Open,
    Closed,
}

#[atomic_enum(SwitchCell)]
#[derive(Debug)]
pub enum Switch {
    On,
    Off,
}
