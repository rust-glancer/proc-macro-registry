use ax_macros::assert_len;

pub type Valid = assert_len!(b"A", 1..=1);

assert_len!(VALUE, 1..5, pub fn literal() {}, pub fn fallback() {});

pub const VALUE: &str = "text";
