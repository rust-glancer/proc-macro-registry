pub use ftth_rsip::Error;
use ftth_rsip::{Param, Uri};
use rsip_derives::{NewType, UriAndParamsHelpers, Utf8Tokenizer};

#[derive(NewType)]
pub struct RouteName(String);

#[derive(NewType)]
pub struct Priority(u16);

#[derive(UriAndParamsHelpers)]
pub struct ExtensionHeader {
    pub uri: Uri,
    pub params: Vec<Param>,
}

#[derive(Utf8Tokenizer)]
pub struct Tokenizer<'a> {
    pub name: &'a [u8],
    pub value: Option<&'a [u8]>,
}
