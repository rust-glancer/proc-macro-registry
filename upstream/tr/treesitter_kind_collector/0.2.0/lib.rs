#[treesitter_kind_collector::tree_sitter_kinds("node-types.json")]
pub struct NodeKindTypes;

pub const NODE_KINDS: &[&str] = NodeKindTypes::NODE_TYPES;
pub const ARGUMENT: &str = NodeKindTypes::ARGUMENT;
