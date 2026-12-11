#[derive(result_like::BoolLike)]
pub enum Pick {
    Enabled,
    Disabled,
}

#[derive(result_like::OptionLike)]
pub enum OptionalArg<T = String> {
    Present(T),
    Missing,
}

#[derive(result_like::ResultLike)]
pub enum Outcome<T, E> {
    Ready(T),
    Refused(E),
}

pub fn convert(value: OptionalArg<u32>) -> Outcome<u32, &'static str> {
    Outcome::from_result(value.ok_or("missing argument"))
}
