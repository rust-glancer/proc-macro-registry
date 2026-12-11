extern crate alloc;

use jacquard_common::{BosStr, CowStr, IntoStatic as _};
use jacquard_derive::{IntoStatic, LexiconSchema, lexicon, lexicon_union, open_union};
use jacquard_lexicon::schema::LexiconSchema as _;
use serde::Serialize;

#[derive(IntoStatic, LexiconSchema)]
#[nsid = "com.example.message"]
pub struct Message {
    pub count: i64,
}

#[lexicon_union]
#[derive(Serialize)]
pub enum Payload {
    #[serde(rename = "com.example.created")]
    Created,
    #[serde(rename = "com.example.updated")]
    Updated,
}

pub fn witness(message: Message) -> (Message, &'static str, &'static [&'static str]) {
    (
        message.into_static(),
        Message::nsid(),
        Payload::LEXICON_UNION_REFS,
    )
}

#[lexicon]
#[derive(Serialize)]
pub struct Record<S: BosStr = CowStr<'static>> {
    pub name: S,
}

#[open_union]
#[derive(Serialize)]
pub enum Open<S: BosStr> {
    Named(S),
}

pub fn data_types() -> (Record, Open<CowStr<'static>>) {
    let name = CowStr::new_static("entry");
    (
        Record {
            name: name.clone(),
            extra_data: None,
        },
        Open::Named(name),
    )
}
