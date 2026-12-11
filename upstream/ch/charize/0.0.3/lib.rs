use charize::charize;

pub const LETTER: char = charize!(語);
pub const GROUPED: char = charize!(([a]));
pub const DIGIT: char = charize!(7);

pub fn matches(value: char) -> bool {
    matches!(value, charize!(P) | charize!(@))
}
