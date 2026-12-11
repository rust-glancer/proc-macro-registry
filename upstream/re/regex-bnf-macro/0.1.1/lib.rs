use regex_bnf::{bnf, parse_string_lit, parse_string_regex, ParseError, StringParser, TextSlice};

bnf! {
    Word = value:r"[a-z]+";
    Comma = token:",";
}
