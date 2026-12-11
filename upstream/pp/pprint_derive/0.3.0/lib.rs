use pprint::{PRINTER, Pretty, pprint};

pub struct Opaque;

#[derive(Pretty)]
#[pprint(verbose, rename = "log")]
pub struct Record<T> {
    #[pprint(rename = "message", indent)]
    value: T,
    #[pprint(skip)]
    private: Opaque,
}

#[derive(Pretty)]
pub struct Text<'s>(&'s str);

#[derive(Pretty)]
pub enum State {
    Pending,
    #[pprint(rename = "done")]
    Complete,
}

pub fn print(record: &Record<String>) -> String {
    format!("{}", pprint(record, PRINTER))
}
