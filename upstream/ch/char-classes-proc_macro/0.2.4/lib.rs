pub fn word(prefix: &str) -> bool {
    char_classes::any!("a-z_", prefix)
}

pub fn nonzero(data: &[u8]) -> bool {
    char_classes::any!(^b"0", data)
}

pub fn is_upper(ch: char) -> bool {
    char_classes::any!("A-Z")(ch)
}
