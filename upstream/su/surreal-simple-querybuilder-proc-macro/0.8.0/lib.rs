use surreal_simple_querybuilder::model;
use surreal_simple_querybuilder::prelude::SchemaField;

model!(Article {
    pub title,
    pub length,
});

pub fn field() -> SchemaField<0> {
    schema::model.title
}
