use wrapped_vec::WrappedVec;

#[derive(WrappedVec)]
/// An entry.
#[CollectionDoc = "All entries."]
#[CollectionName = "Rows"]
pub struct Row(pub u32);

pub fn rows() -> Rows {
    [Row(1), Row(2)].iter().map(|row| Row(row.0)).collect()
}

pub fn values(rows: &Rows) -> impl Iterator<Item = &Row> {
    rows.iter()
}
