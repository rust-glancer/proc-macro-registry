use tygr::{Grammar, Parse, Print, StringEq};

#[derive(Grammar)]
pub struct Pair {
    pub open: StringEq!("("),
    pub close: StringEq!(")"),
}

pub fn parse_trait<T: Parse>() {}
pub fn print_pair(pair: &Pair, buffer: &mut String) {
    parse_trait::<Pair>();
    pair.print_to(buffer);
}
