use splitbits::{combinebits, replacehex, splitbits, splitbits_named_ux, splithex_then_combine};

pub fn split_byte(source: u8) -> (u8, u8) {
    let fields = splitbits!(source, "aaaabbbb");
    (fields.a, fields.b)
}

pub fn build_byte(a: u8, b: u8) -> u8 {
    combinebits!(overflow = truncate, a, b, "aaaabbbb")
}

pub fn replace_nibble(source: u8, a: u8) -> u8 {
    replacehex!(source, "a.")
}

pub fn odd_fields(source: u8) -> (ux::u3, ux::u5) {
    splitbits_named_ux!(source, "aaabbbbb")
}

pub fn swap_nibbles(source: u8) -> u8 {
    splithex_then_combine!(source, "ab", "ba")
}
