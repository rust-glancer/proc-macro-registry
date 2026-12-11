use struct_input::{StructInput, StructInputTrait};

#[derive(StructInput)]
pub struct Input {
    #[struct_input(message = "Name", format = "Name", default = "guest")]
    pub name: String,
    pub note: Option<String>,
    pub count: i32,
}

pub async fn read_config() -> Input {
    Input::from_input().await
}
