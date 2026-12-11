use stilts::Template;

#[derive(Template)]
#[stilts(content = "<p>{% title %}</p>")]
pub struct Page<'a> {
    pub title: &'a str,
}

pub fn markup(title: &str) -> Result<String, std::fmt::Error> {
    Page { title }.render()
}
