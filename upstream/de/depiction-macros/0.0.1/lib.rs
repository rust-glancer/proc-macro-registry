use depiction::Depict;
use std::io;

#[derive(Depict)]
pub struct Record {
    #[depict(as(custom(uppercase)))]
    pub title: String,
    #[depict(skip)]
    pub values: Vec<u32>,
}

#[derive(Depict)]
pub enum Status {
    Missing,
    Present(String),
}

fn uppercase(value: &str) -> io::Result<String> {
    Ok(value.to_uppercase())
}
