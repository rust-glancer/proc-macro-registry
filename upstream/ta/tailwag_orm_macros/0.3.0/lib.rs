use tailwag_orm_macros::{Deleteable, Filterable, GetTableDefinition, Id, Insertable, Updateable};

#[derive(Deleteable, Filterable, GetTableDefinition, Id, Insertable, Updateable)]
pub struct Person {
    pub id: uuid::Uuid,
    pub name: String,
}

pub fn request(name: String) -> PersonCreateRequest {
    PersonCreateRequest { name }
}
