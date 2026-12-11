use t4rust_derive::Template;

#[derive(Template)]
#[TemplatePath = "./example.tt"]
pub struct Greeting {
    pub name: String,
}
