use sauron::html::attributes::Attribute;
use sauron::html::units::px;
use sauron::{
    extract_skip_diff, jss, jss_with_media, node, style, view, Application, Cmd, Node, SkipDiff,
};

pub struct App {
    pub name: String,
}

impl Application for App {
    type MSG = ();

    fn update(&mut self, _: Self::MSG) -> Cmd<Self::MSG> {
        Cmd::none()
    }

    view! { <div>{sauron::text(&self.name)}</div> }
}

pub fn heading() -> Node<()> {
    let content = sauron::text("hello");
    node! { <div class="heading">{content}</div> }
}

pub fn diff() -> SkipDiff {
    extract_skip_diff! { <ul class="entries">{content}</ul> }
}

pub fn styles() -> (String, String, Attribute<()>) {
    (
        jss! { ".item": { background_color: "red", "border-color": "blue" } },
        jss_with_media! { "@media print": { ".item": { opacity: 1 } } },
        style! { margin: px(4), color: "blue" },
    )
}
