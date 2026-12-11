use eml_codec_derives::{instrument_input, ContainsUtf8, FuzzEq, ToStringFromPrint};

mod print {
    pub const FMT_NOFOLD: bool = false;

    pub fn print_to_string(_fold: &bool, _marker: &super::Marker) -> String {
        "marker".to_owned()
    }
}

pub trait FuzzEq {
    fn fuzz_eq(&self, other: &Self) -> eyre::Result<()>;
}

impl FuzzEq for String {
    fn fuzz_eq(&self, other: &Self) -> eyre::Result<()> {
        eyre::ensure!(self == other);
        Ok(())
    }
}

pub trait ContainsUtf8 {
    fn contains_utf8(&self) -> bool;
}

impl ContainsUtf8 for String {
    fn contains_utf8(&self) -> bool {
        !self.is_ascii()
    }
}

#[derive(ToStringFromPrint)]
pub struct Marker;

#[derive(FuzzEq, ContainsUtf8)]
pub struct Header {
    pub text: String,
    #[fuzz_eq(use_eq)]
    #[contains_utf8(ignore)]
    pub value: u32,
}

#[cfg(feature = "trace-input")]
mod utils {
    pub fn bytes_to_trace_string(input: &[u8]) -> String {
        String::from_utf8_lossy(input).into_owned()
    }
}

#[instrument_input("trace-input")]
pub fn read(input: &[u8]) -> usize {
    input.len()
}

#[derive(ContainsUtf8)]
pub struct Label(#[contains_utf8(ignore)] pub String);
