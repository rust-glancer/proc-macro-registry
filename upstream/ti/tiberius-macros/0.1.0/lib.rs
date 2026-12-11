use tiberius::{SqlTableDataRow, TableValueRow};

#[derive(TableValueRow)]
pub struct OwnedRow {
    #[colname = "ItemId"]
    pub number: i32,
    pub value: String,
}

#[derive(TableValueRow)]
pub struct BorrowedRow<'a> {
    pub payload: &'a [u8],
}

pub fn bind_rows<'a>(owned: &OwnedRow, borrowed: &BorrowedRow<'a>, row: &mut SqlTableDataRow<'a>) {
    owned.bind_fields(row);
    borrowed.bind_fields(row);
}
