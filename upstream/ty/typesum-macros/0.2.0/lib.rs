use typesum::{kinded, sumtype};

#[kinded]
pub enum Record {
    Empty,
    Text(String),
    Flag { set: bool },
}

#[sumtype(only = from)]
pub enum Value {
    Text(String),
    Flag(bool),
}

pub fn exercise(text: String) -> (RecordKind, Value) {
    (Record::Empty.kind(), Value::from(text))
}

#[kinded(name = "EntryGroup")]
pub enum Entry {
    Main = 2,
    Backup,
}

pub fn group() -> EntryGroup {
    Entry::Main.kind()
}
