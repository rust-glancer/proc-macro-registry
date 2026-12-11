use enumscribe::{
    EnumDeserialize, EnumSerialize, ScribeCowStr, ScribeStaticStr, ScribeString, TryScribeCowStr,
    TryScribeStaticStr, TryScribeString, TryUnscribe, Unscribe,
};

#[derive(ScribeStaticStr, ScribeString, ScribeCowStr, EnumSerialize, EnumDeserialize)]
pub enum Code {
    Ok,
    #[enumscribe(str = "retry-soon")]
    Retry,
}

#[derive(TryScribeStaticStr, TryScribeString, TryScribeCowStr, TryUnscribe)]
pub enum Incomplete {
    #[enumscribe(str = "now")]
    Immediate,
    #[enumscribe(ignore)]
    Private(u32),
}

#[derive(Unscribe, ScribeCowStr)]
pub enum Flexible {
    Normal,
    #[enumscribe(other)]
    Unknown(String),
}

#[derive(TryUnscribe)]
pub enum NamedFallback {
    Default(),
    #[enumscribe(other)]
    Unknown {
        name: String,
    },
}
