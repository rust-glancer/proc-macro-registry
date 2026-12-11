use exonum_derive::{BinaryValue, ExecutionFail, FromAccess, ObjectHash, RequireArtifact};
use exonum_merkledb::{access::Access, Entry};
use serde::{Deserialize, Serialize};

#[derive(BinaryValue, ObjectHash, Serialize, Deserialize)]
#[binary_value(codec = "bincode")]
pub struct Bytes {
    pub value: u32,
}

#[derive(FromAccess)]
pub struct Schema<T: Access> {
    pub value: Entry<T::Base, u32>,
}

#[derive(Debug, ExecutionFail)]
pub enum Fault {
    /// Missing input.
    Missing = 1,
}

#[derive(RequireArtifact)]
#[require_artifact(name = "storage", version = "1.0")]
pub struct Storage;
