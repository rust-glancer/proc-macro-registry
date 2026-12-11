use sails_reflect_hash::ReflectHash;

#[derive(sails_reflect_hash_derive::ReflectHash)]
pub struct Record {
    pub value: u64,
}
