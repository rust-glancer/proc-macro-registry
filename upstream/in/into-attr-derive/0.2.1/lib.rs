use dot_generator::{attr, id};
use dot_structures::{Attribute, Id};
use into_attr::IntoAttribute;
use into_attr_derive::IntoAttribute;

#[derive(IntoAttribute)]
pub struct Width(f64);

#[derive(Debug, IntoAttribute)]
pub enum Kind {
    Regular,
    Strict_,
}

pub fn witness() -> (Attribute, Attribute) {
    (Width(2.0).into_attr(), Kind::Strict_.into_attr())
}
