mod scoped {
    use sea_orm::entity::prelude::*;
    use toolkit_db::secure::{EntityScope, Scopable, ScopableEntity};

    #[derive(Clone, Debug, Eq, PartialEq, DeriveEntityModel, Scopable)]
    #[sea_orm(table_name = "scoped_records")]
    #[secure(tenant_col = "tenant_id", resource_col = "id", no_owner, no_type)]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i64,
        pub tenant_id: i64,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}

    pub fn scope() -> EntityScope<Column> {
        Entity::SCOPE
    }
}

pub use scoped::scope;
