use std::str::FromStr;

use unhtml::{FromHtml, FromText};

#[derive(FromText)]
pub struct Count(u32);

impl FromStr for Count {
    type Err = std::num::ParseIntError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

#[derive(FromHtml)]
pub struct Row {
    #[html(selector = "strong")]
    pub count: Count,
}
