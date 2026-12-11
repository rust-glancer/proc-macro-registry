peg::parser! {
    pub grammar literals() for str {
        pub rule ok() = "yes"
        pub rule score(points: u32) -> u32 = "yes" "!" { points }
    }
}

peg::parser! {
    pub grammar grouped() for str {
        pub rule answer() -> i32 = ("yes" / "ok") { 1 }
    }
}

pub fn points(input: &str) -> Result<u32, peg::error::ParseError<peg::str::LineCol>> {
    literals::score(input, 2)
}

pub fn answer(input: &str) -> Result<i32, peg::error::ParseError<peg::str::LineCol>> {
    grouped::answer(input)
}

peg::parser! {
    grammar forwarding() for str {
        rule inner() -> u32 = "yes" { 2 }
        pub rule outer() -> u32 = inner()
    }
}

pub fn forward(input: &str) -> Result<u32, peg::error::ParseError<peg::str::LineCol>> {
    forwarding::outer(input)
}
