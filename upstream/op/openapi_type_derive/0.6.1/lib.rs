use openapi_type::OpenapiType;

#[derive(OpenapiType)]
#[openapi(rename = "PublicRecord", deny_unknown_fields)]
pub struct Record {
    #[openapi(rename = "label")]
    name: String,
    #[openapi(skip)]
    internal: bool,
}

#[derive(OpenapiType)]
#[openapi(tag = "kind")]
pub enum Event {
    Created { id: u32 },
    Deleted { id: u32 },
}

pub fn schema() -> openapi_type::OpenapiSchema {
    Record::schema()
}
