use sqlx_oldapi::{Decode, Encode, FromRow, Type};

#[derive(Type)]
#[sqlx(transparent)]
pub struct UserId(pub i64);

#[derive(Encode)]
pub struct Encoded(pub i64);

#[derive(Decode)]
pub struct Decoded(pub i64);

#[derive(FromRow)]
pub struct Record {
    pub id: UserId,
    #[sqlx(default)]
    pub imported: bool,
}

#[derive(FromRow)]
pub struct Pair(pub UserId, pub bool);

#[sqlx_oldapi::test]
async fn round_trip() -> Result<(), sqlx_oldapi::Error> {
    Ok(())
}
