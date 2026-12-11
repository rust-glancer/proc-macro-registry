use std::marker::PhantomData;

use midnight_serialize::{Deserializable, Serializable, Tagged};

#[derive(Debug, PartialEq, Serializable)]
#[tag = "witness-record"]
pub struct Record<T> {
    pub value: T,
}

#[derive(Serializable)]
#[tag = "witness-marker"]
#[phantom(T)]
pub struct Marker<T> {
    pub phantom: PhantomData<T>,
}

pub struct NoCodec;

pub fn exercise() -> std::io::Result<()> {
    let before = Record { value: 21_u16 };
    let mut bytes = Vec::new();
    before.serialize(&mut bytes)?;
    assert_eq!(before.serialized_size(), bytes.len());
    assert_eq!(
        Record::<u16>::deserialize(&mut bytes.as_slice(), 16)?,
        before
    );

    assert!(Record::<u16>::tag().starts_with("witness-record("));
    assert_eq!(Marker::<NoCodec>::tag(), "witness-marker");
    let _ = Marker::<NoCodec>::deserialize(&mut &[][..], 16)?;
    Ok(())
}
