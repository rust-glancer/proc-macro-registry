use salsa::Setter;

#[derive(salsa::SalsaValue)]
pub struct Location {
    pub offset: u32,
}

#[salsa::db]
#[derive(Clone, Default)]
pub struct Db {
    storage: salsa::Storage<Self>,
}

#[salsa::db]
impl salsa::Database for Db {}

#[salsa::db]
pub trait Queries: salsa::Database {}

#[salsa::db]
impl Queries for Db {}

#[salsa::accumulator]
pub struct Diagnostic(String);

#[salsa::input(constructor = from_path, singleton)]
pub struct File {
    #[get(path_ref)]
    pub path: String,
    #[set(update_encoding)]
    #[returns(copy)]
    #[default]
    pub encoding: u16,
}

pub fn check(db: &mut Db) {
    let file = File::from_path(db, "sample.rs".into());
    file.update_encoding(db).to(16);
    assert_eq!(file.path_ref(db), "sample.rs");
    assert_eq!(file.encoding(db), 16);
    assert!(File::try_get(db) == Some(file));
}

#[salsa::interned(constructor = intern)]
pub struct Symbol<'db> {
    #[get(text)]
    #[returns(deref)]
    pub key: String,
    #[returns(copy)]
    pub ordinal: u32,
}

pub fn read_interned(db: &Db) -> (&str, u32) {
    let symbol = Symbol::intern(db, "sample", 1u32);
    (symbol.text(db), symbol.ordinal(db))
}
