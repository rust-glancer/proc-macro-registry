#[rust_pattern_macros::simple_factory(Send + Sync)]
pub trait Service {
    fn start(&self);
}

#[rust_pattern_macros::observable(state = u32, error = String)]
pub struct Subject {
    pub state: u32,
}

pub fn notify(subject: &Subject) -> Result<(), String> {
    subject.notify(&subject.state)
}
