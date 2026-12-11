pub fn byte_index(byte: u8) -> Option<usize> {
    match_lookup::gen_ascii_match!(byte, b"abcd")
}

pub fn character_index(character: char) -> Option<usize> {
    match_lookup::gen_char_match!(character, "é日a")
}
