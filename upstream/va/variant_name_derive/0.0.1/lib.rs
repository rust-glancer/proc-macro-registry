use variant_name_derive::VariantName;

pub trait VariantName {
    fn variant_name(&self) -> &'static str;
    fn variant_names() -> &'static [&'static str];
}

#[derive(VariantName)]
pub enum Message {
    Stop,
    Set(u32),
    Update { value: u8 },
}

#[derive(VariantName)]
pub struct Header;
