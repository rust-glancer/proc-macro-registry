#[whichever::dispatchable(name = format_carrier)]
pub trait Format {
    fn format(&self) -> String;
}

impl Format for String {
    fn format(&self) -> String {
        self.clone()
    }
}

#[whichever::dispatch(Format)]
pub enum Value {
    Text(String),
}

pub fn text(value: String) -> Value {
    value.into()
}
