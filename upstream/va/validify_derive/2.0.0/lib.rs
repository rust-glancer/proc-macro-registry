use validify::{schema_err, schema_validation, Payload, Validate, ValidationErrors, Validify};

#[derive(Validate)]
pub struct User {
    #[validate(email)]
    pub address: String,
}

#[derive(Validify, Payload)]
pub struct Data {
    #[modify(trim)]
    pub name: String,
    pub count: Option<u64>,
}

#[schema_validation]
pub fn check(data: &Data) -> Result<(), ValidationErrors> {
    if data.name.is_empty() {
        schema_err!("missing", "Data required");
    }
}
