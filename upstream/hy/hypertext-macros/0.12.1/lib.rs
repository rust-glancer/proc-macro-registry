use hypertext::context::AttributeValue;
use hypertext::{
    Raw, Renderable, attribute, attribute_borrow, attribute_static, component, maud, maud_borrow,
    maud_static, rsx, rsx_borrow, rsx_static,
};

pub fn owned_maud(value: String) -> impl Renderable {
    maud! { div { "Hi " (value) } }
}

pub fn borrowed_maud(value: &str) -> String {
    maud_borrow! { div { "Hi " (value) } }.render().into_inner()
}

pub fn owned_rsx(value: String) -> impl Renderable {
    rsx! { <div>"Hi " (value)</div> }
}

pub fn borrowed_rsx(value: &str) -> String {
    rsx_borrow! { <div>"Hi " (value)</div> }
        .render()
        .into_inner()
}

pub const MAUD: Raw<&str> = maud_static! { span {} };
pub const RSX: Raw<&str> = rsx_static! { <span></span> };
pub const ATTRIBUTE: Raw<&str, AttributeValue> = attribute_static!("example");

pub fn owned_attribute(value: String) -> impl Renderable<AttributeValue> {
    attribute! { (value) }
}

pub fn borrowed_attribute(value: &str) -> String {
    let rendered = attribute_borrow! { (value) };
    let mut buffer = hypertext::Buffer::new();
    rendered.render_to(buffer.as_attribute_buffer());
    buffer.rendered().into_inner()
}

#[component(pub Card)]
fn card(title: &String, count: u64) -> impl Renderable {
    maud! { (title) (count) }
}

#[derive(Renderable)]
#[maud(p { (self.name) })]
#[attribute((self.name))]
pub struct Page {
    pub name: String,
}
