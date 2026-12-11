use field_accessor::FieldAccessor;

#[derive(FieldAccessor)]
pub struct Window {
    pub width: u32,
    pub height: u32,
    pub title: String,
}

#[derive(FieldAccessor)]
pub struct Label {
    pub text: String,
}

pub fn window_title(window: &Window) -> Option<&String> {
    match window.getenum("title").ok()? {
        WindowFieldEnum::title(text) => Some(text),
        _ => None,
    }
}

pub fn label_text(label: &Label) -> &String {
    label.get("text").expect("text is a String field")
}
