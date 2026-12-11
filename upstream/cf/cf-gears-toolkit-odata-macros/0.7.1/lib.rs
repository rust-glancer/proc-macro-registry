use toolkit_odata::filter::FilterField;
use toolkit_odata::schema::{FieldRef, Schema};
use toolkit_odata_macros::ODataFilterable;

#[derive(toolkit_sdk::ODataSchema)]
pub struct Product {
    #[odata(name = "product_name")]
    pub name: String,
}

#[derive(ODataFilterable)]
pub struct Query {
    #[odata(filter(kind = "String", orderable = false))]
    pub name: String,
}

pub fn field() -> FieldRef<ProductSchema, String> {
    product::name()
}

pub fn schema_name() -> &'static str {
    ProductSchema::field_name(ProductField::Name)
}

pub fn filters() -> &'static [QueryFilterField] {
    QueryFilterField::FIELDS
}
