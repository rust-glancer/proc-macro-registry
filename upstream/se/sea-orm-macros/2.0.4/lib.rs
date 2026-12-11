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

    use super::note::Entity;

    #[derive(DeriveActiveModel, DeriveActiveModelBehavior)]
    pub struct Record {
        pub id: i32,
        #[sea_orm(ignore)]
        pub local: Vec<String>,
    }
}

#[derive(DeriveIden)]
#[sea_orm(iden = "owner-id")]
pub struct OwnerKey;

#[derive(DeriveColumn)]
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

    #[derive(DerivePrimaryKey)]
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
