use reformation::Reformation;

#[derive(Reformation)]
#[reformation("widget {id}", fromstr = true)]
pub struct Widget {
    pub id: u32,
}

#[derive(Reformation)]
#[reformation("Word: {}")]
pub struct Word<'a>(pub &'a str);

pub fn widget(input: &str) -> Result<Widget, reformation::Error> {
    input.parse()
}

pub fn word(input: &str) -> Result<Word<'_>, reformation::Error> {
    Word::parse(input)
}
