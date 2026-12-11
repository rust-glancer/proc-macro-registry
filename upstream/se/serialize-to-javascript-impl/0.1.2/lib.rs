use serialize_to_javascript::{default_template, DefaultTemplate, Options, Serialized, Template};

#[derive(Template)]
#[default_template("template.js")]
pub struct Page<'source> {
    pub count: usize,
    #[raw]
    pub category: &'source str,
}

pub fn exercise() -> serialize_to_javascript::Result<Serialized> {
    assert!(Page::RAW_TEMPLATE.contains("__TEMPLATE_count__"));
    let data = Page {
        count: 42,
        category: "3 + 4",
    };
    data.render_default(&Options::default())
}
