#[rust_sitter::grammar("witness")]
pub mod syntax {
    #[rust_sitter::language]
    #[derive(Debug, PartialEq)]
    pub struct Code {
        #[rust_sitter::leaf(pattern = r"[0-9]+", transform = parse_decimal)]
        pub value: u32,
        #[rust_sitter::skip(false)]
        pub seen: bool,
    }

    fn parse_decimal(value: &str) -> u32 {
        value.parse().expect("the grammar matches decimal digits")
    }
}

pub fn exercise() -> Result<(), Vec<rust_sitter::errors::ParseError>> {
    let _language = syntax::language();
    let parsed = syntax::parse("45")?;
    assert_eq!(
        parsed,
        syntax::Code {
            value: 45,
            seen: false,
        },
    );
    Ok(())
}
