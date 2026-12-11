use in_str::in_str;

pub fn is_character(value: char) -> bool {
    in_str!("éa")(value)
}

pub fn is_byte(value: u8) -> bool {
    in_str!(b"a\xff")(value)
}
