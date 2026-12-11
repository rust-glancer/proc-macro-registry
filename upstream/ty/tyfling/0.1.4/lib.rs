#[tyfling::binary(.0)]
pub struct Binary(u8);

#[tyfling::debug(.0)]
pub struct Debug(u8);

#[tyfling::display("Value: {value}")]
pub struct Display {
    value: u8,
}

#[tyfling::lower_exp(.0)]
pub struct LowerExp(f32);

#[tyfling::lower_hex(.0)]
pub struct LowerHex(u8);

#[tyfling::octal(.0)]
pub struct Octal(u8);

#[tyfling::pointer(.0)]
pub struct Pointer(*const u8);

#[tyfling::upper_exp(.0)]
pub struct UpperExp(f32);

#[tyfling::upper_hex(.0)]
pub struct UpperHex(u8);

pub fn render() -> String {
    format!("{}", Display { value: 42 })
}

#[tyfling::display]
pub enum Status {
    #[tyfling::display("ready")]
    Ready,
    #[tyfling::display("busy")]
    Busy,
}

pub fn show_status(status: Status) -> String {
    status.to_string()
}
