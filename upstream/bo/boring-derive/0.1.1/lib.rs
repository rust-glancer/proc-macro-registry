#[derive(boring_derive::From)]
pub struct Session(u32);

#[derive(boring_derive::From)]
pub enum Input {
    Text(String),
    #[from(skip)]
    Number(u32),
}

#[derive(boring_derive::Builder)]
pub struct Config {
    pub name: String,
    #[builder(no_into)]
    pub amount: u32,
    #[builder(skip)]
    pub marker: bool,
}

#[derive(boring_derive::From)]
pub struct Pair {
    pub first: String,
    pub second: u32,
}

pub fn from_tuple() -> Pair {
    (String::from("value"), 3).into()
}
