use sscanf::{
    sscanf, sscanf_parser, sscanf_parser_with_regex, sscanf_with_regex, FromScanf, Parser,
};

#[derive(FromScanf)]
#[sscanf(transparent)]
pub struct Count(pub u32);

#[derive(FromScanf)]
#[sscanf(autogen = "lowercase")]
pub enum Venue {
    Home,
    Away,
}

#[derive(FromScanf)]
pub enum Reply {
    #[sscanf(format = "ok {}")]
    Success(u8),
    #[sscanf(skip)]
    Other,
}

pub fn reply(input: &str) -> Option<Reply> {
    sscanf!(input, "{}", Reply)
}

pub fn read_line(input: &str) -> Option<(bool, u16)> {
    sscanf!(input, "{1} {0}", u16, bool)
}

pub fn read_regex(input: &str) -> Option<(bool, u16)> {
    sscanf_with_regex!(input, "{1} {0}", u16, bool)
}

pub fn parser<'a>() -> Parser<'a, (bool, u16)> {
    sscanf_parser!("{1} {0}", u16, bool)
}

pub fn regex_parser<'a>() -> Parser<'a, (bool, u16)> {
    sscanf_parser_with_regex!("{1} {0}", u16, bool)
}

pub fn read_count(input: &str) -> Option<Count> {
    sscanf!(input, "{}", Count)
}
