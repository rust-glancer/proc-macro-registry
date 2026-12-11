use str_newtype::StrNewType;

#[derive(StrNewType)]
#[newtype(owned(WordBuf), noderef)]
#[repr(transparent)]
pub struct Word(str);

impl Word {
    pub const fn validate_bytes(bytes: &[u8]) -> bool {
        bytes.len() == 1 && bytes[0].is_ascii_alphabetic()
    }

    pub const fn validate_str(value: &str) -> bool {
        Self::validate_bytes(value.as_bytes())
    }
}

#[derive(StrNewType)]
#[newtype(infallible, owned(TextBuf))]
#[repr(transparent)]
pub struct Text(str);
