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

#[salsa::db]
pub trait SourceDatabase: Queries + 'static {
    fn as_queries(&self) -> &dyn Queries;
}

#[salsa::db]
impl<T: Queries + 'static> SourceDatabase for T {
    fn as_queries(&self) -> &dyn Queries {
        self
    }
}

#[derive(salsa::SalsaValue)]
pub struct Stored<'db, T: Clone> {
    pub name: Symbol<'db>,
    pub value: T,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, salsa::Supertype)]
pub enum FileId<'db> {
    Disk(File),
    Memory(Symbol<'db>),
}

#[salsa::tracked]
pub fn title(db: &dyn Queries, file: File) -> String {
    file.path_ref(db).clone()
}

#[salsa::tracked(returns(as_ref))]
pub fn lookup(db: &dyn Queries, file: File) -> Option<String> {
    Some(title(db, file).clone())
}

#[salsa::tracked(constructor = create)]
pub struct Report<'db> {
    #[returns(copy)]
    pub id: u32,
    #[tracked]
    #[get(text)]
    pub body: String,
}

#[salsa::tracked(returns(copy))]
pub fn report(db: &dyn Queries, file: File) -> Report<'_> {
    Report::create(db, 1, title(db, file).clone())
}

#[salsa::tracked]
impl File {
    #[salsa::tracked(returns(deref))]
    pub fn display(self, db: &dyn Queries) -> String {
        self.path_ref(db).clone()
    }
}

pub fn read_query(db: &Db, file: File) {
    use salsa::plumbing::AsId;
    let name = title(db, file);
    let text = file.display(db);
    let result = lookup(db, file);
    let row = report(db, file);
    let _: (&String, &str, Option<&String>, &String, u32) =
        (name, text, result, row.text(db), row.id(db));
    let _: salsa::Id = FileId::Disk(file).as_id();
}

mod qualified {
    use super::{Db, File, Queries};

    type Result<T> = std::result::Result<T, u16>;

    #[salsa::tracked(returns(as_deref))]
    fn path(db: &dyn Queries, file: File) -> std::result::Result<String, u32> {
        Ok(super::title(db, file).clone())
    }

    pub fn check(db: &Db, file: File) -> Result<()> {
        let error = path(db, file).unwrap_err();
        let _: &u32 = error;
        Ok(())
    }
}
