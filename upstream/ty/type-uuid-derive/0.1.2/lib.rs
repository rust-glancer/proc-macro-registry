pub use type_uuid::{Bytes, TypeUuid};

#[derive(TypeUuid)]
#[uuid = "63d36a54-2513-4c3e-b606-1764afab733e"]
pub struct Record;

pub mod legacy {
    pub struct Record;
}

type_uuid_derive::external_type_uuid!(legacy::Record, "8a9a9f08-7952-4cf8-aa3e-3d31c229ea59");

pub fn id() -> Bytes {
    legacy::Record::UUID
}
