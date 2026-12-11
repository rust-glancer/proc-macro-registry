use static_regular_grammar::RegularGrammar;

/// An ASCII protocol label.
///
/// ```abnf
/// label = "item" 1*DIGIT
/// ```
#[derive(RegularGrammar)]
#[grammar(ascii, sized(LabelBuf))]
pub struct Label([u8]);

pub fn label(input: &str) -> Result<LabelBuf, InvalidLabel<String>> {
    input.parse()
}

pub fn borrowed(input: &[u8]) -> Result<&Label, InvalidLabel<&[u8]>> {
    Label::new(input)
}
