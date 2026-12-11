#[termo_gen::display]
pub struct Record {
    pub id: u32,
    pub label: String,
}

pub fn render(record: &Record) -> String {
    format!("{record:?}")
}
