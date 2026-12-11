use empty_type::EmptyType;

#[derive(EmptyType)]
pub struct Record {
    pub id: u32,
    pub active: bool,
    pub maybe: Option<String>,
    #[empty(fail_safe)]
    pub retries: u8,
    #[empty(default)]
    pub name: String,
}
