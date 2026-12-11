#![allow(dead_code)]

use bilge::prelude::*;

#[bitsize(8, new = pub)]
#[derive(
    FromBits, DebugBits, DefaultBits, BinaryBits, JsonSchemaBits, SerializeBits, DeserializeBits,
)]
pub struct Header {
    #[default(true)]
    pub loaded: bool,
    pub index: u7,
}

#[bitsize(8, new = pub)]
#[derive(BuilderBits)]
pub struct Toggle {
    pub enabled: bool,
    reserved: u7,
}

#[bitsize(2)]
#[derive(TryFromBits, BinaryBits)]
pub enum State {
    Off = 0,
    On = 1,
}

fn check() {
    let mut header = Header::default();
    header.toggle_loaded();
    let _: u8 = header.into();
    let _: Header = 0u8.into();
    let _: Toggle = Toggle::builder().enabled(true).build();
    let _: Result<State, bilge::BitsError> = State::try_from(u2::new(1));
    let _: schemars::Schema = schemars::schema_for!(Header);
}
