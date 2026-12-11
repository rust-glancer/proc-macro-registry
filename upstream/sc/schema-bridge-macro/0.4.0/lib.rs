#[derive(schema_bridge::SchemaBridge)]
pub struct UserId(pub u64);

#[derive(schema_bridge::SchemaBridge)]
#[schema_bridge(string_conversion)]
pub enum Status {
    Ready,
    Closed,
}

#[derive(schema_bridge::SchemaBridge)]
pub struct Profile {
    pub name: String,
}
