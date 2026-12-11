use simx::event_rules;

pub struct Lamp {
    active: bool,
}

pub trait DevsModel {
    fn events_int(&self);
    fn event_rules_scheduling(&self) -> &str;
    fn event_rules(&self) -> String;
}

#[event_rules]
impl Lamp {
    pub fn switch(&mut self) {
        self.active = true;
    }
}

#[event_rules]
impl DevsModel for Lamp {
    fn events_int(&self) {}
}
