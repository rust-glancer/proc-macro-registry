use df_derive::ToDataFrame;

#[derive(ToDataFrame)]
pub struct Row {
    pub count: u32,
    pub label: String,
    pub active: bool,
    #[df_derive(skip)]
    pub cache: Vec<u64>,
}
