use arc_handle::arc_handle;

#[arc_handle]
pub trait Greeter {
    fn name(&self) -> &str;

    fn greet(&self, guest: &str) -> String;
}

pub struct DefaultGreeter;

impl GreeterImpl for DefaultGreeter {
    fn name(&self) -> &str {
        "default"
    }

    fn greet(&self, guest: &str) -> String {
        format!("Hello {guest}, from {}", self.name())
    }
}

pub fn greet(guest: &str) -> String {
    Greeter::new(DefaultGreeter).greet(guest)
}
