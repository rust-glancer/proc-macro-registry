use rand_construct::{RandConstruct, RandConstructEnvironment};

#[derive(RandConstructEnvironment)]
pub struct Environment;

#[derive(RandConstruct)]
pub struct Empty;

#[derive(RandConstruct)]
pub struct Pair {
    pub lhs: Empty,
    pub rhs: Empty,
}
