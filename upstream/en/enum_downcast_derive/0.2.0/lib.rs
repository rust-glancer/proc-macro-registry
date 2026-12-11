use enum_downcast::EnumDowncast;

#[derive(EnumDowncast)]
pub enum Value {
    Number(u32),
    Text {
        contents: String,
    },
    #[enum_downcast(skip)]
    Ignored(bool),
}
