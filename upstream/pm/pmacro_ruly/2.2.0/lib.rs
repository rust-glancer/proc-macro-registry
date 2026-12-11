use std::fmt;

pmacro_ruly::create_enum!(Token[[Word({ ("[A-Za-z]+") })]]);

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        pmacro_ruly::create_match!(Token[[Word({ ("[A-Za-z]+") })]]);
        write!(f, "")
    }
}
