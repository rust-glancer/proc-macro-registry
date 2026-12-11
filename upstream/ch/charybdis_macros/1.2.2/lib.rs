use charybdis::macros::{charybdis_model, charybdis_udt_model, charybdis_view_model};
use charybdis::types::{Text, Uuid};

#[charybdis_model(table_name = people, partition_keys = [id], clustering_keys = [])]
pub struct Person {
    pub id: Uuid,
    pub name: Text,
}

#[charybdis_view_model(
    table_name = people_by_name,
    base_table = people,
    partition_keys = [name],
    clustering_keys = []
)]
pub struct ByName {
    pub name: Text,
}

#[charybdis_udt_model(type_name = address)]
pub struct Address {
    pub street: Text,
}
