extern crate bart;
extern crate bart_derive;

#[derive(bart_derive::BartDisplay)]
#[template_string = "Hello {{name}}"]
pub struct Greeting<'a> {
    pub name: &'a str,
}
