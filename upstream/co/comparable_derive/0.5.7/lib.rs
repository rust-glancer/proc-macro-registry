use comparable::Comparable;

#[derive(Comparable)]
pub struct Row {
    pub score: u32,
}

#[derive(Comparable)]
#[no_description]
#[comparable_change_suffix(Diff)]
pub struct RawRow {
    pub score: u32,
}

pub fn describe_row(row: &Row) -> RowDesc {
    row.describe()
}
