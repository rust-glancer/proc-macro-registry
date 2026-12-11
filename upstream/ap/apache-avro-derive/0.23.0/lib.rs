#![allow(dead_code)]

use apache_avro::{
    AvroSchema as DeriveSchema, AvroSchemaComponent,
    schema::{Name, NamespaceRef, Schema},
};
use std::collections::HashSet;

#[derive(DeriveSchema)]
struct Record<T: AvroSchemaComponent> {
    value: T,
    #[avro(with = schema_for_number)]
    custom: i64,
}

fn schema_for_number(_: &mut HashSet<Name>, _: NamespaceRef) -> Schema {
    Schema::Long
}

#[derive(DeriveSchema)]
enum Status {
    Open,
    Closed,
}

#[derive(DeriveSchema)]
#[serde(transparent)]
struct Transparent<T: Clone>
where
    T: AvroSchemaComponent,
{
    value: T,
    #[serde(skip)]
    internal: String,
}

fn check() {
    let _: Schema = <Record<i64> as apache_avro::AvroSchema>::get_schema();
    let _: Schema = <Status as apache_avro::AvroSchema>::get_schema();
    let _: Schema = <Transparent<i64> as apache_avro::AvroSchema>::get_schema();
}
