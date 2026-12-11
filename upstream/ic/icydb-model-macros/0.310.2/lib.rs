#[icydb::request_execution]
pub fn count() -> u16 {
    4
}

#[icydb::request_execution]
pub async fn read(id: u16) -> Result<u16, icydb::Error> {
    Ok(id)
}

#[icydb::test]
fn catalog() {
    assert_eq!(2 + 2, 4);
}

#[derive(
    icydb_model::Deref,
    icydb_model::DerefMut,
    icydb_model::Inner,
    icydb_model::Display,
    icydb_model::Add,
    icydb_model::AddAssign,
    icydb_model::Sub,
    icydb_model::SubAssign,
    icydb_model::Mul,
    icydb_model::MulAssign,
    icydb_model::Div,
    icydb_model::DivAssign,
    icydb_model::Rem,
    icydb_model::RemAssign,
    icydb_model::Product,
    icydb_model::Sum,
    icydb_model::Neg,
)]
pub struct Value(pub i32);
