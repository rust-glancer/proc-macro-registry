use es_fluent::{EsFluent, EsFluentChoice, EsFluentLabel, EsFluentVariants};

#[derive(EsFluent)]
pub struct Greeting<'a> {
    pub name: &'a str,
}

#[derive(EsFluentChoice)]
pub enum Status {
    Ready,
    Busy,
}

#[derive(EsFluentLabel)]
pub struct Heading;

#[derive(EsFluentVariants)]
pub enum Language {
    English,
    French,
}

pub fn variant() -> LanguageVariants {
    LanguageVariants::English
}
