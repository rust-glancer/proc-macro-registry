use sailfish::{RenderResult, Template, TemplateMut, TemplateOnce, TemplateSimple};

#[derive(Template)]
#[template(path = "hello.stpl")]
pub struct Shared<'a> {
    pub name: &'a str,
}

#[derive(sailfish_macros::TemplateMut)]
#[template(source = "Hello <%= self.name %>")]
pub struct Mutable {
    pub name: String,
}

#[derive(sailfish_macros::TemplateOnce)]
#[template(source = "Hello <%= self.name %>")]
pub struct Once {
    pub name: String,
}

#[derive(TemplateSimple)]
#[template(source = "Hello <%= name %>")]
pub struct Simple {
    pub name: String,
}

pub fn shared(name: &str) -> RenderResult {
    Shared { name }.render()
}

pub fn mutable(template: &mut Mutable) -> RenderResult {
    template.render_mut()
}

pub fn once(template: Once) -> RenderResult {
    template.render_once()
}

pub fn simple(template: Simple) -> RenderResult {
    template.render_once()
}
