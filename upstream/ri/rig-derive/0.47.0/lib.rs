#![allow(dead_code)]

use rig_core::{ContextValue, Embed, rig_tool};
use serde::{Deserialize, Serialize};

#[derive(ContextValue, Serialize, Deserialize)]
struct SessionId(String);

#[derive(ContextValue, Serialize, Deserialize)]
#[context(key = "tenant")]
struct Tenant(String);

#[derive(Embed)]
struct Message {
    #[embed]
    text: String,
    #[embed(embed_with = "prepare")]
    tags: String,
}

fn prepare(
    embedder: &mut rig_core::embeddings::embed::TextEmbedder,
    value: String,
) -> Result<(), rig_core::embeddings::embed::EmbedError> {
    rig_core::embeddings::embed::Embed::embed(&value, embedder)
}

#[rig_tool(
    name = "sum",
    description = "Adds values",
    params(b = "second"),
    required(a, b)
)]
fn add(a: i32, b: i32) -> Result<i32, std::io::Error> {
    Ok(a + b)
}

fn check() {
    let _: &'static str = <Tenant as rig_core::tool::ContextValue>::KEY;
    let _: &'static str = <SessionId as rig_core::tool::ContextValue>::KEY;
    let _: &'static str = <Add as rig_core::tool::Tool>::NAME;
    fn embeddable<T: rig_core::embeddings::embed::Embed>() {}
    embeddable::<Message>();
}
