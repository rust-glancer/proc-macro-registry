cratestack::include_server_schema!("schema.cstack", db = None);

pub fn schema_metadata() -> (&'static str, [u8; 32], usize) {
    (
        cratestack_schema::SCHEMA_PATH,
        cratestack_schema::SCHEMA_SHA256_BYTES,
        cratestack_schema::MODEL_COUNT,
    )
}
