#[derive(krust_sitter::Rule)]
#[language]
pub enum Arithmetic {
    Number(#[leaf(re(r"\d+"))] i32),
}

pub fn grammar() -> String {
    <Arithmetic as krust_sitter::Language>::produce_grammar()
}
