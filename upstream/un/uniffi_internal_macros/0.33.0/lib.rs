use uniffi_meta::Checksum;
use uniffi_pipeline::{MapNode, Node, Result};

#[derive(Checksum)]
pub struct Shape<T: Checksum> {
    pub field: T,
    #[checksum_ignore]
    pub temporary: String,
}

#[derive(Debug, Node)]
pub struct Child {
    pub text: String,
}

#[derive(Debug, Node)]
pub struct Tree {
    pub child: Child,
    pub count: u32,
}

pub struct Context;

pub mod previous {
    use uniffi_pipeline::{MapNode, Node};

    #[derive(Debug, Node, MapNode)]
    pub struct Old {
        pub text: String,
    }

    #[derive(Debug, Node, MapNode)]
    pub struct Kept {
        pub number: u32,
    }
}

#[derive(MapNode)]
#[map_node(from(previous::Old))]
pub struct Current {
    pub text: String,
}

uniffi_pipeline::use_prev_node!(previous::Kept);

pub fn map(old: previous::Old, kept: Kept) -> Result<(Current, Kept)> {
    let context = Context;
    Ok((old.map_node(&context)?, kept.map_node(&context)?))
}
