use expo_modules_rs::prelude::*;

#[derive(expo_module_macro::ExpoRecord)]
pub struct Query {
    #[field(key = "searchTerm", required)]
    pub text: String,
    pub page: Option<u32>,
}

pub struct Math;

#[expo_module_macro::expo_module("Math")]
impl Math {
    #[constant]
    pub const LABEL: &str = "demo";

    #[js_name("plusOne")]
    fn plus_one(value: f64) -> f64 {
        value + 1.0
    }
}

pub fn module_definition() -> ModuleDefinition {
    Math::definition()
}

pub struct Network;

#[expo_module_macro::expo_module("Network")]
impl Network {
    #[async_fn]
    #[js_name("fetchInfo")]
    fn fetch_info(id: String) -> String {
        id
    }
}
