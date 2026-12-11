#[derive(askama_enum::EnumTemplate)]
#[template(ext = "txt", source = "ready")]
pub enum View {
    Start,
    End,
}
