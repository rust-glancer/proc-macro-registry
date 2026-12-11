#[derive(Default)]
pub struct Panel {
    pub title: String,
    pub width: u16,
    pub children: Vec<Text>,
}

impl Panel {
    fn resize(&mut self, width: u16) {
        self.width = width;
    }

    fn add_view_child(&mut self, child: Text) {
        self.children.push(child);
    }
}

pub struct Text(pub String);

impl Text {
    fn new(message: &str) -> Self {
        Self(message.to_owned())
    }
}

pub fn main_panel(title: String, width: u16, message: &str) -> Panel {
    view::view! {
        Panel(title: title).resize(width) { Text(message) }
    }
}

pub fn repeated(labels: &[&str]) -> Panel {
    view::view! {
        Panel { For(label in labels.iter()) { Text(label) } }
    }
}
