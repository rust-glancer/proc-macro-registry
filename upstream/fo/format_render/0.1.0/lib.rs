use serde_json::json;

pub trait FormatRender {
    fn pretty(&self) -> String;
    fn id_only(&self) -> String;
    fn csv(&self) -> String;
    fn json(&self) -> String;
}

#[derive(serde::Serialize, format_render::FormatRender)]
pub struct Record {
    pub id: u32,
    pub name: String,
}
