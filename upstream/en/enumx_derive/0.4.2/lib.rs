use enumx::Enum;
use enumx::predefined::*;

pub type Choice = Enum!(u8, bool);

#[derive(enumx::FromVariant)]
pub enum Input {
    Count(u8),
    Flag(bool),
}

#[derive(enumx::Proto)]
pub enum Data {
    Count(u8),
    Flag(bool),
}

#[derive(enumx::Exchange)]
pub enum Output {
    Count(u8),
    Flag(bool),
}
