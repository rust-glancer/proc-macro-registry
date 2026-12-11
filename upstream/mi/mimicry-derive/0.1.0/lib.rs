#[derive(Default, mimicry::Mock, mimicry::CallReal)]
pub struct State {
    switch: mimicry::RealCallSwitch,
}

impl State {
    fn identity(&self, value: u32) -> u32 {
        value
    }
}

#[mimicry::mock(using = "State")]
pub fn identity(value: u32) -> u32 {
    value
}
