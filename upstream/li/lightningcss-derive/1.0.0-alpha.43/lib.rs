use cssparser::{ParseError, Parser};
use lightningcss::{
    error::{ParserError, PrinterError},
    printer::Printer,
    traits::{Parse, ToCss},
    visitor::{self, Visit},
};

#[derive(lightningcss_derive::Parse, lightningcss_derive::ToCss)]
#[css(case = lower)]
pub enum Keyword {
    DefaultValue,
    Alternative,
}

#[derive(lightningcss_derive::Visit)]
pub struct Container {
    pub values: Vec<u32>,
    #[skip_visit]
    pub metadata: String,
    #[skip_type]
    pub count: u32,
}
