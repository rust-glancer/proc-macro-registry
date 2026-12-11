use turbosql::{execute, select, update, Error, Turbosql};

#[derive(Default, Turbosql)]
pub struct Person {
    pub rowid: Option<i64>,
    pub name: Option<String>,
    pub age: Option<i64>,
}

pub fn selected(name: &str, number: i64) -> Result<(Vec<Person>, Option<i64>), Error> {
    let records = select!(Vec<Person> "WHERE name = ?", name)?;
    let scalar = select!(Option<i64> "SELECT ?" number)?;
    Ok((records, scalar))
}

pub fn edited(rowid: i64) -> Result<(usize, usize), Error> {
    let updated = update!("person SET age = 1 WHERE rowid = ?", rowid)?;
    let removed = execute!("DELETE FROM person WHERE rowid = ?", rowid)?;
    Ok((updated, removed))
}
