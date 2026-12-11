use gtmpl_derive::Gtmpl;

#[derive(Gtmpl)]
pub struct Record {
    count: u8,
    text: String,
}

#[derive(Gtmpl)]
pub struct Counter(u8);

pub fn value(record: Record) -> gtmpl_value::Value {
    record.into()
}
