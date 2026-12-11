#[derive(Clone, Debug, Eq, PartialEq, Hash, venndb::Any)]
pub enum Department {
    #[any]
    Any,
    Analysis,
}

#[derive(Debug, venndb::VennDB)]
pub struct User {
    pub enabled: bool,
    #[venndb(filter)]
    pub department: Department,
}

pub fn first_enabled(db: &UserDB) -> Option<&User> {
    db.query()
        .enabled(true)
        .execute()
        .map(|result| result.first())
}

pub fn first_in_department(db: &UserDB) -> Option<&User> {
    db.query().department(Department::Analysis).any()
}

pub fn wildcard(department: Department) -> bool {
    venndb::Any::is_any(&department)
}
