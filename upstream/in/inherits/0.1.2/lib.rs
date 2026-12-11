use inherits::{inherits, new_type};

pub struct Base {
    pub version: u8,
}

#[inherits(Base)]
pub struct Child {
    pub age: u8,
}

#[new_type]
pub struct Text(pub String);

pub fn version(child: &Child) -> u8 {
    child.version
}
