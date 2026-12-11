use type_hash::TypeHash;

pub struct Opaque;
pub struct Foreign;
pub type Shape = u32;

#[derive(TypeHash)]
pub struct Message {
    pub sequence: u64,
    #[type_hash(skip)]
    pub omitted: Opaque,
    #[type_hash(foreign_type)]
    pub other: Foreign,
    #[type_hash(as = "crate::Shape")]
    pub value: Opaque,
}

#[derive(TypeHash)]
pub struct Pair<T, U>(pub T, pub U);

pub fn hashes() -> (u64, u64) {
    (Message::type_hash(), Pair::<u32, String>::type_hash())
}
