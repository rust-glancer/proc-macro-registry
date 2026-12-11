#[macro_use]
extern crate bson;

extern crate magnet_derive;
extern crate magnet_schema;
extern crate serde;

use magnet_derive::BsonSchema;
use magnet_schema::BsonSchema as _;

#[derive(BsonSchema, serde::Serialize)]
pub struct Card {
    #[serde(rename = "card-id")]
    pub id: String,
    pub value: i64,
}

pub fn schema() -> bson::Document {
    Card::bson_schema()
}

#[derive(BsonSchema)]
pub struct Pair<L, R>
where
    L: Clone,
{
    pub left: L,
    pub right: R,
}

pub fn pair_schema() -> bson::Document {
    Pair::<String, i64>::bson_schema()
}
