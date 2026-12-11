use std::rc::Rc;

use default_struct_builder::DefaultBuilder;

pub trait Handle {}

#[derive(DefaultBuilder)]
pub struct Settings {
    count: u32,
    #[builder(into)]
    title: String,
    #[builder(skip)]
    unused: bool,
    handler: Box<dyn Handle>,
    #[builder(keep_outer)]
    name: Rc<String>,
    #[builder(into)]
    label: Option<String>,
}

#[derive(DefaultBuilder)]
pub struct SameType<T> {
    #[builder(keep_type)]
    value: T,
}

pub fn configure(settings: Settings, handler: impl Handle + 'static) -> Settings {
    settings
        .count(3)
        .title("demo")
        .handler(handler)
        .name(Rc::new(String::from("named")))
        .label(Some("configured"))
}

#[derive(DefaultBuilder)]
pub struct Borrowed<'a> {
    name: &'a str,
}

pub fn rename<'a>(options: Borrowed<'a>, name: &'a str) -> Borrowed<'a> {
    options.name(name)
}
