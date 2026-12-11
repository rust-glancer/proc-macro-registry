use base_message::{
    FieldSection, FieldType, FieldValueError, ascii_text,
    combination::{List, Singleton},
};

pub struct Host<'a>(pub &'a str);

impl<'a> FieldType<'a> for Host<'a> {
    type Combination = Singleton;

    fn parse(value: &'a [u8]) -> Result<Self, FieldValueError> {
        ascii_text(value).map(Self)
    }
}

pub struct Accept(pub String);

impl FieldType<'_> for Accept {
    type Combination = List;

    fn parse(value: &[u8]) -> Result<Self, FieldValueError> {
        Ok(Self(ascii_text(value)?.to_owned()))
    }
}

#[derive(FieldSection)]
#[fields(forbid("transfer-encoding"))]
pub struct Request<'a> {
    #[field("host")]
    pub host: Host<'a>,
    #[field("accept", invalid = "ignore")]
    pub accept: Vec<Accept>,
}

#[derive(FieldSection)]
pub struct Envelope<'a> {
    #[fields(flatten)]
    pub request: Request<'a>,
}
