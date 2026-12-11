use oracle::{Row, RowValue};

#[derive(RowValue)]
pub struct Sample {
    #[row_value(rename = "display_label")]
    pub display_name: String,
    #[row_value(rename = "CUSTOM", with = "decode")]
    pub field: String,
}

fn decode(row: &Row, name: &str) -> oracle::Result<String> {
    row.get(name)
}

pub fn read(row: &Row) -> oracle::Result<Sample> {
    Sample::get(row)
}
