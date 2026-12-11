use transitive::Transitive;

pub struct Raw(pub u8);
pub struct Intermediate(pub u8);

#[derive(Transitive)]
#[transitive(from(Raw, Intermediate))]
pub struct Decoded(pub u8);

impl From<Raw> for Intermediate {
    fn from(value: Raw) -> Self {
        Self(value.0)
    }
}

impl From<Intermediate> for Decoded {
    fn from(value: Intermediate) -> Self {
        Self(value.0)
    }
}

pub fn decode(raw: Raw) -> Decoded {
    Decoded::from(raw)
}
