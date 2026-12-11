use pagetop::{AutoDefault, html};

#[derive(AutoDefault)]
pub struct Panel {
    pub header: String,
}

pub fn panel(title: &str) -> pagetop::html::Markup {
    html! { (title) }
}

#[pagetop::main]
async fn main() {}

#[pagetop::test]
async fn ready() {}

#[derive(AutoDefault)]
pub enum Mode {
    Live,
    #[default]
    Inactive,
}

#[derive(AutoDefault)]
pub struct Pair(pub u8, pub String);
