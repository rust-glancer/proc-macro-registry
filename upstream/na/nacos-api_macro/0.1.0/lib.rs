use nacos_api::model::Dto;
use std::collections::HashMap;

#[derive(nacos_api_macro::Dto)]
pub struct Filter {
    pub service_name: Option<String>,
    pub page_size: Option<u32>,
}

pub fn mapping(filter: &Filter) -> HashMap<String, String> {
    let mut map = HashMap::new();
    filter.mapping(&mut map);
    map
}
