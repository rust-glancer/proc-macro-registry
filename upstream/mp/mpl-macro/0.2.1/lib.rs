use mpl_macro::FastParse;

#[derive(FastParse)]
#[mplg = "parentheses.mplg"]
pub struct ParenParser;

pub fn parse(input: &[u8]) -> Result<Vec<mpl::fast::Token>, mpl::fast::ParseError> {
    ParenParser.fast_parse(input)
}
