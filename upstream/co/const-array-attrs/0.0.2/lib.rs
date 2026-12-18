use const_array_attrs::{keywords, sorted};

#[sorted]
pub const OPTIONS: [(&str, u8); 3] = [("phase", 3), ("begin", 1), ("end", 2)];

#[keywords(pub TRANSITIONS)]
const COMMANDS: [(&str, u8); 1] = [("run", 2)];

pub fn transition() -> (u8, u8, u8, Option<&'static u8>) {
    TRANSITIONS[0]
}
