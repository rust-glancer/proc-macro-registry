use netidx_derive::{FromValue, IntoValue, Pack};

#[derive(Pack)]
#[pack(unwrapped)]
pub struct Packet {
    #[pack(skip)]
    pub cache: bool,
    #[pack(default)]
    pub count: u32,
}

#[derive(FromValue, IntoValue)]
pub struct Settings {
    #[value(rename = "rate")]
    pub speed: u32,
    #[value(skip)]
    pub local_only: bool,
}

#[derive(FromValue, IntoValue)]
pub enum Mode {
    #[value(rename = "on")]
    Enabled,
    Disabled,
}

#[derive(FromValue, IntoValue)]
pub struct Count(u32);

pub fn count(value: u32) -> anyhow::Result<netidx_value::Value> {
    Ok(Count::from_value(value.into())?.into())
}
