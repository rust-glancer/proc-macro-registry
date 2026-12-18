use dbnexus::sea_orm::entity::prelude::*;
use dbnexus::{db_entity, db_repository};

#[db_entity(
    table_name = "users",
    primary_key = "id",
    permissions(roles = ["admin"], operations = ["read"]),
    cache(ttl = 60)
)]
#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub name: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

#[db_repository(table = "users")]
pub struct UserRepository;

pub fn repository(repo: &UserRepository) -> &dyn UserRepositoryTrait {
    repo
}

pub fn entity_configuration() -> (&'static [&'static str], String) {
    (Model::allowed_roles(), Model::cache_key(1_i64))
}
