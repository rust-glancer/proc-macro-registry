use cli_table::{Row, RowStruct, Table, Title};

fn render(value: &u64) -> String {
    value.to_string()
}

#[derive(Table)]
pub struct Record {
    #[table(title = "User", order = 1, bold)]
    pub user: String,
    #[table(title = "Count", display_fn = "render", order = 2)]
    pub count: u64,
    #[table(skip)]
    pub token: Option<String>,
}

pub fn describe(record: Record) -> [RowStruct; 3] {
    [Record::title(), (&record).row(), record.row()]
}
