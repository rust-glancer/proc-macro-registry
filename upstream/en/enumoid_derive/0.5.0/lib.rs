use enumoid::{Enumoid, generate_enumoid};

#[derive(Enumoid)]
#[index_type(u16)]
#[bitset_word_types(u32)]
pub enum Choice {
    First = 3,
    Last = 8,
}

#[derive(Enumoid)]
pub enum Outer {
    Leaf,
    Nested(Choice),
}

#[derive(Enumoid)]
pub struct Wrapped(Choice);

generate_enumoid!(#[index_type(u16)] pub Page, Number, 1..=3);
generate_enumoid!(Slot, Slot, 0..3);
