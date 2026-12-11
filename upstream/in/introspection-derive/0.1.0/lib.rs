extern crate introspection;
#[macro_use]
extern crate introspection_derive;

use introspection::{Introspection, IntrospectionInfo};

#[derive(Introspection)]
pub enum Mode {
    High,
    Low(u32),
}

pub fn metadata() -> IntrospectionInfo {
    Mode::introspection()
}
