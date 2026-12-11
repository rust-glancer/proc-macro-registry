use alt_serde::de::value::{BorrowedStrDeserializer, Error, U16Deserializer};
use alt_serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(crate = "alt_serde", transparent)]
pub struct Id(pub u16);

#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(crate = "alt_serde", transparent)]
pub struct Borrowed<'data>(pub &'data str);

pub fn exercise<'data>(text: &'data str) -> Result<(Id, Borrowed<'data>), Error> {
    fn check<T: Serialize>() {}
    check::<Id>();
    check::<Borrowed<'_>>();

    let id = Id::deserialize(U16Deserializer::<Error>::new(42))?;
    let borrowed = Borrowed::deserialize(BorrowedStrDeserializer::<Error>::new(text))?;
    Ok((id, borrowed))
}
