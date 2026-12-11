use tera_template_macro::TeraTemplate;

#[derive(serde::Serialize, TeraTemplate)]
#[template(path = "message.html")]
pub struct Message {
    pub text: String,
}

pub fn render(message: &Message, tera: &tera::Tera) -> String {
    message.render(tera)
}
