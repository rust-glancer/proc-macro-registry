use count_tts::count_tts;

pub const EMPTY: u8 = count_tts!();
pub const GROUP: u8 = count_tts!(outer (a b c));
pub const COMPOUND: u8 = count_tts!(path::segment 'a);
