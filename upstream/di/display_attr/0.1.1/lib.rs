#[macro_use]
extern crate display_attr;

#[derive(DisplayAttr)]
#[display(fmt = "name={}, code={}", name, code)]
pub struct Record {
    name: String,
    code: u32,
}

#[derive(DisplayAttr)]
pub enum Event {
    #[display(fmt = "empty")]
    Empty,
    #[display(fmt = "{}/{}", _1, _0)]
    Pair(u8, u8),
    #[display(fmt = "{}", details)]
    Data { details: String },
}

#[derive(DisplayAttr)]
#[display(fmt = "number {}", _0)]
pub struct Number(u16);

pub fn render(record: &Record, event: &Event, number: &Number) -> String {
    format!("{record}: {event} ({number})")
}
