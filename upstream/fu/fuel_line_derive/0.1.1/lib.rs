use fuel_line_derive::Render;

pub trait Render {
    fn render(&self) -> String;
}

#[derive(Render)]
#[TemplateName = "message.txt"]
pub struct Message {
    pub name: String,
}

pub fn render(name: String) -> String {
    Message { name }.render()
}
