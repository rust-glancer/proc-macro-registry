use kaja_web::prelude::*;

#[kaja_web_component::component("sample-view")]
struct Sample {
    #[attribute]
    primary: bool,
}

impl Component for SampleComponent {
    fn connected(&self) {}
    fn disconnected(&self) {}
    fn attribute_changed(&self, _name: &str, _old: &str, _new: &str) {}
}
