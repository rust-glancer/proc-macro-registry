use just_template::{Template, tmpl};

pub fn build(title: &str, size: usize) -> Template {
    let mut template = Template::from("{{title}}");
    tmpl!(template, title = title);
    tmpl!(template, button { { label = title, width = size } });
    template
}
