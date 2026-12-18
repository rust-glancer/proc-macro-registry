extern crate clone_fields;
#[macro_use]
extern crate fields_converter_derive;

use clone_fields::{CloneFrom, CloneInto};

#[derive(Duplicate, CloneFields, EqFields, OrdFields, MoveFields)]
#[destinations("Copied")]
#[add_derives(Clone, Debug)]
pub struct Original<'a, T> {
    pub label: &'a str,
    pub value: T,
}

pub fn convert(source: Original<'_, u32>) -> bool {
    let copied: Copied<'_, u32> = source.clone_into();
    let copy: Original<'_, u32> = CloneFrom::clone_from(&copied);
    let moved: Copied<'_, u32> = copy.into();
    source <= moved
}
