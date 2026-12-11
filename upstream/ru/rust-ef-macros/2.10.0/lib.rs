use rust_ef::model_builder::{EntityTypeBuilder, IEntityTypeConfiguration};
use rust_ef::{column, entity, linq, DbContextKey, DbEnum, EntityType, FromRow};

#[derive(Clone, Debug, EntityType)]
#[table("entries")]
pub struct Entry {
    #[primary_key]
    pub id: i64,
    #[column("entry_name")]
    pub name: String,
}

#[derive(FromRow)]
pub struct EntrySummary {
    pub total: i64,
}

#[derive(DbEnum)]
pub enum Status {
    Pending,
    #[db_value("active")]
    Active,
}

#[derive(Clone, Copy, Debug, DbContextKey, Eq, Hash, PartialEq)]
pub enum Database {
    Primary,
    #[key("entry-archive")]
    Archive,
}

#[derive(Default)]
pub struct EntryConfig;

#[entity(Entry, "entry-archive")]
impl IEntityTypeConfiguration<Entry> for EntryConfig {
    fn configure(&self, builder: &mut EntityTypeBuilder<'_, Entry>) {
        builder.to_table("archived_entries");
    }
}

pub fn query_parts() -> (&'static str, rust_ef::query::Predicate<Entry>) {
    (column!(Entry::name), linq!(|entry: Entry| true))
}
