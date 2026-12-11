use nested_enum_utils::{common_fields, enum_conversions};

#[enum_conversions(Outer)]
pub enum Request {
    Read(u32),
    Write(String),
}

#[enum_conversions]
pub enum Outer {
    Request(Request),
}

#[common_fields({ id: u32 })]
pub enum Response {
    Success { count: u16 },
    Failure {},
}

pub fn round_trip() -> Result<u32, Outer> {
    let outer: Outer = 42u32.into();
    outer.try_into()
}

pub fn response(id: u32) -> Response {
    Response::Success { count: 2, id }
}
