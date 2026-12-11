use yarte::{auto, yformat, yformat_html, ywrite, ywrite_html, ywrite_min};

#[derive(yarte::Template)]
#[template(src = "<p>{{name}}</p>")]
pub struct Message<'a> {
    pub name: &'a str,
}

#[derive(yarte::TemplateText)]
#[template(src = "<p>{{name}}</p>")]
pub struct MessageText<'a> {
    pub name: &'a str,
}

#[derive(yarte::TemplateMin)]
#[template(src = "<p>{{name}}</p>")]
pub struct MessageMin<'a> {
    pub name: &'a str,
}

#[derive(yarte::TemplateBytes)]
#[template(src = "<p>{{name}}</p>")]
pub struct MessageBytes<'a> {
    pub name: &'a str,
}

#[derive(yarte::TemplateBytesText)]
#[template(src = "<p>{{name}}</p>")]
pub struct MessageBytesText<'a> {
    pub name: &'a str,
}

#[derive(yarte::TemplateBytesMin)]
#[template(src = "<p>{{name}}</p>")]
pub struct MessageBytesMin<'a> {
    pub name: &'a str,
}

#[derive(yarte::Serialize)]
pub struct Summary {
    pub count: usize,
}

pub fn render(name: &str) -> (String, String, String) {
    let plain = yformat!("{{name}}");
    let markup = yformat_html!("<p>{{name}}</p>");
    let mut buffer = auto!(ywrite!(String, "{{name}}"));
    ywrite_html!(buffer, "<p>{{name}}</p>");
    ywrite_min!(buffer, "<p>{{name}}</p>");
    (plain, markup, buffer)
}
