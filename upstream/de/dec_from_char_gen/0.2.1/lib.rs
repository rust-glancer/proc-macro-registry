pub const fn decimal(value: char) -> Option<u8> {
    dec_from_char_gen::digit_parse_mappings!(value)
}

pub const ARABIC_TWO: Option<u8> = decimal('٢');
