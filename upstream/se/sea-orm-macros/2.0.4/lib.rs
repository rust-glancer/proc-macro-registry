use sea_orm::entity::prelude::*;
use sea_orm::{
    ActiveValue, DeriveDisplay, DeriveValueType, FromQueryResult, Statement, TryFromU64, raw_sql,
    strum::IntoEnumIterator,
};

pub mod owner {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, DeriveActiveModelBehavior)]
    #[sea_orm(table_name = "owners")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
}

pub mod note {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, DeriveActiveModelBehavior)]
    #[sea_orm(table_name = "notes", schema_name = "tenant")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        pub title: String,
        pub owner_id: i32,
        #[sea_orm(ignore)]
        pub scratch: Vec<String>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {
        #[sea_orm(
            belongs_to = "super::owner::Entity",
            from = "Column::OwnerId",
            to = "super::owner::Column::Id"
        )]
        Owner,
    }
}

#[derive(FromQueryResult)]
pub struct Inner {
    pub id: i32,
}

#[derive(FromQueryResult)]
pub struct Projection {
    #[sea_orm(from_alias = "title")]
    pub label: String,
    #[sea_orm(nested(prefix = "child_"))]
    pub child: Inner,
    #[sea_orm(skip)]
    pub cache: Vec<String>,
}

#[derive(DeriveValueType)]
pub struct Key(pub i32);

#[derive(EnumIter, DeriveDisplay)]
pub enum Priority {
    High,
    #[strum(disabled)]
    #[sea_orm(display_value = "internal")]
    Internal,
}

pub fn typed_fields(model: note::ActiveModel) -> (ActiveValue<i32>, ActiveValue<String>) {
    (model.id, model.title)
}

pub fn named_relation() -> RelationDef {
    note::Relation::Owner.def()
}

pub fn numeric_key(value: u64) -> Result<Key, sea_orm::DbErr> {
    Key::try_from_u64(value)
}

pub fn priority_iterator() -> PriorityIter {
    Priority::iter()
}

pub fn sql_statement() -> Statement {
    raw_sql!(Sqlite, "SELECT id FROM notes")
}

pub mod manual {
    use sea_orm::entity::prelude::*;

    #[derive(Copy, Clone, Default, Debug, DeriveEntity)]
    #[sea_orm(table_name = "manuals", model = Model)]
    pub struct Entity;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, DeriveActiveModelBehavior)]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    #[derive(DeriveIntoActiveModel)]
    pub struct Draft {
        pub id: i32,
    }

    pub fn into_model(draft: Draft) -> ActiveModel {
        sea_orm::IntoActiveModel::into_active_model(draft)
    }
}

pub mod direct {
    use sea_orm::entity::prelude::*;

    use super::owner::Entity;

    #[derive(Clone, Debug, DeriveModel, DeriveActiveModel, DeriveActiveModelBehavior)]
    pub struct Record {
        pub id: i32,
        #[sea_orm(ignore)]
        pub local: Vec<String>,
    }
}

#[derive(DeriveIden)]
#[sea_orm(iden = "owner-id")]
pub struct OwnerKey;

#[derive(Copy, Clone, Debug, DeriveColumn)]
pub enum ReportColumn {
    #[sea_orm(column_name = "display_title")]
    Title,
}

#[derive(serde::Deserialize, serde::Serialize, sea_orm::FromJsonQueryResult)]
pub struct Preferences {
    pub enabled: bool,
}

pub fn json_value(preferences: Preferences) -> sea_orm::Value {
    preferences.into()
}

pub mod primary_key {
    use super::note::Column;
    use sea_orm::{DerivePrimaryKey, PrimaryKeyToColumn};

    #[derive(Copy, Clone, Debug, DerivePrimaryKey)]
    pub enum Key {
        Id,
    }

    pub fn key(column: Column) -> Option<Key> {
        Key::from_column(column)
    }
}

#[derive(sea_orm_migration::prelude::DeriveMigrationName)]
pub struct Migration;

pub fn migration_name(value: &Migration) -> &str {
    sea_orm_migration::MigrationName::name(value)
}

pub mod link {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, DeriveActiveModelBehavior)]
    #[sea_orm(table_name = "links")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub user_id: i32,
        #[sea_orm(primary_key, enum_name = "TagID")]
        pub tag_id: i64,
        #[sea_orm(column_name = "kind")]
        pub r#type: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    pub fn columns() -> [Column; 3] {
        [Column::UserId, Column::TagID, Column::Type]
    }

    pub fn key(value: (i32, i64)) -> <PrimaryKey as PrimaryKeyTrait>::ValueType {
        value
    }

    pub fn key_column() -> Column {
        PrimaryKey::TagID.into_column()
    }

    pub fn extended(model: Model) -> Model {
        model.into_ex()
    }
}

use owner::Entity as Owner;

#[derive(Clone, Debug, DeriveModel)]
#[sea_orm(entity = Owner)]
pub struct OwnerRow {
    pub id: i32,
}

#[derive(DerivePartialModel)]
#[sea_orm(entity = "note::Entity")]
pub struct Summary {
    #[sea_orm(from_col = "title")]
    pub label: String,
}

fn check_projection<T: sea_orm::PartialModelTrait>() {}
const _: fn() = check_projection::<Summary>;

#[derive(Debug, Clone, PartialEq, Eq, EnumIter, DeriveActiveEnum)]
#[sea_orm(db_type = "Enum", enum_name = "status")]
pub enum Status {
    #[sea_orm(string_value = "open")]
    Open,
    #[sea_orm(string_value = "closed")]
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq, EnumIter, DeriveActiveEnum)]
#[sea_orm(rs_type = "i32", db_type = "Integer")]
pub enum Code {
    Low = 1,
    #[sea_orm(num_value = 3)]
    High,
}

pub fn status_value(label: &str) -> Result<sea_orm::sea_query::Enum, DbErr> {
    Ok(Status::try_from(label)?.to_value())
}

pub fn code_value(code: Code) -> i32 {
    code.to_value()
}

pub mod article {
    use sea_orm::entity::prelude::*;

    #[sea_orm::model]
    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "articles")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(unique)]
        pub slug: String,
        pub rank: Option<i32>,
        #[sea_orm(column_type = "Text")]
        pub body: Option<String>,
    }

    impl ActiveModelBehavior for ActiveModel {}

    pub fn draft() -> ActiveModelEx {
        ActiveModel::builder().set_slug("news")
    }

    pub fn by_slug() -> sea_orm::Select<Entity> {
        Entity::find_by_slug("news")
    }

    pub fn article_slug(article: ModelEx) -> String {
        article.slug
    }

    pub fn article_column() -> sea_orm::NumericColumnNullable<Entity> {
        Entity::COLUMN.rank
    }

    pub fn body_column() -> sea_orm::StringColumnNullable<Entity> {
        Entity::COLUMN.body
    }
}

pub mod tag {
    use sea_orm::entity::prelude::*;

    #[sea_orm::compact_model]
    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "tags")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    pub fn tag_id(tag: ModelEx) -> i32 {
        tag.id
    }
}
