use postgres_types::{FromSql as Decode, ToSql as Encode};

#[derive(Debug, Decode, Encode)]
#[postgres(name = "item")]
pub struct Row<T>
where
    T: Clone,
{
    #[postgres(name = "shown")]
    pub hidden: T,
}

#[derive(Debug, Decode, Encode)]
#[postgres(rename_all = "snake_case", allow_mismatch)]
pub enum State {
    Open,
    #[postgres(name = "done")]
    Closed,
}

#[derive(Debug, postgres_types::FromSql, postgres_types::ToSql)]
#[postgres(transparent)]
pub struct Key(pub i64);

#[derive(Debug, Decode, Encode)]
pub struct Pair<A, B>
where
    A: Clone,
{
    pub first: A,
    pub second: B,
}

fn codec<T: for<'a> Decode<'a> + Encode>() {}
const _: fn() = codec::<Row<i32>>;
const _: fn() = codec::<State>;
const _: fn() = codec::<Key>;
const _: fn() = codec::<Pair<i32, String>>;

#[derive(Debug, Decode, Encode)]
pub struct Packet<T: Clone = String, const N: usize = 2> {
    pub value: T,
}

#[derive(Debug, Encode)]
pub struct Borrowed<'s, T: Clone> {
    pub value: T,
    pub label: &'s str,
}

const _: fn() = codec::<Packet<String, 3>>;

pub fn decode_packet(
    ty: &postgres_types::Type,
    bytes: &[u8],
) -> Result<Packet<String, 3>, Box<dyn std::error::Error + Sync + Send>> {
    Packet::<String, 3>::from_sql(ty, bytes)
}
