#[derive(ormlite::TableMeta)]
#[ormlite(table = "records", database = "sqlite")]
pub struct Meta {
    #[ormlite(primary_key)]
    pub id: i64,
    pub visible: bool,
}

#[derive(ormlite::FromRow, ormlite::IntoArguments)]
#[ormlite(database = "sqlite")]
pub struct Row {
    pub count: i64,
}

#[derive(ormlite::Model)]
#[ormlite(database = "sqlite")]
pub struct Person {
    pub id: i64,
    pub name: String,
}

#[derive(ormlite::Insert)]
#[ormlite(returns = "Person", database = "sqlite")]
pub struct InsertPerson {
    pub name: String,
}

#[derive(ormlite::Enum)]
pub enum State {
    Active,
    Archived,
}
