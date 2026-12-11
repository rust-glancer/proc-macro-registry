#![recursion_limit = "256"]

#[derive(typenum_uuid_derive::TypeId)]
pub struct User;

pub type UserId = <User as typenum_uuid_trait::TypeId>::Id;
