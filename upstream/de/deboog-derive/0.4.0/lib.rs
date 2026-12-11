#[derive(deboog::Deboog)]
pub struct Record {
    pub name: String,
    #[deboog(mask = "hidden")]
    pub note: String,
    #[deboog(skip)]
    pub scratch: u8,
}

pub fn report(record: &Record) -> String {
    format!("{record:?}")
}

#[derive(deboog::Deboog)]
pub struct Wrapped(#[deboog(mask = "hidden")] pub String);
