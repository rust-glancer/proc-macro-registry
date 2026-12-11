use tree_hash::{Hash256, TreeHash};
use tree_hash_derive::TreeHash;

#[derive(TreeHash)]
pub struct Record {
    pub value: u64,
    #[tree_hash(skip_hashing)]
    pub cache: String,
}

#[derive(TreeHash)]
#[tree_hash(enum_behaviour = "union")]
pub enum Amount {
    Small(u64),
    Large(u32),
}

#[derive(TreeHash)]
#[tree_hash(enum_behaviour = "transparent")]
pub enum Message {
    Record(Record),
}

pub fn roots(amount: &Amount, message: &Message) -> (Hash256, Hash256) {
    (amount.tree_hash_root(), message.tree_hash_root())
}
