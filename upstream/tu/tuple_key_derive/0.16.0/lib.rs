use tuple_key_derive::TypedTupleKey;

#[derive(Debug, Clone, PartialEq, Eq, TypedTupleKey)]
pub struct Key {
    #[tuple_key(1)]
    pub id: u64,

    #[tuple_key(2)]
    #[reverse]
    pub revision: u32,

    #[tuple_key(3)]
    pub marker: (),
}

pub fn encode(key: Key) -> tuple_key::TupleKey {
    key.into()
}

pub fn decode(bytes: tuple_key::TupleKey) -> Result<Key, tuple_key::SError> {
    Key::try_from(bytes)
}
