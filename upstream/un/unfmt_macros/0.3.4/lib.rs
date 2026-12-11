use unfmt::unformat;

pub fn text(input: &str) -> Option<&str> {
    unformat!("{:&str}", input, true)
}

pub fn integer(input: &str) -> Option<u32> {
    unformat!("{:u32}", input)
}

pub fn data(input: &[u8]) -> Option<&[u8]> {
    unformat!(b"{:&[u8]}", input)
}
