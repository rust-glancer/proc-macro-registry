use mogwai::prelude::{View, ViewChild, ViewProperties};

#[derive(ViewChild, ViewProperties)]
pub struct Panel<V: View> {
    #[child]
    #[properties]
    pub wrapper: V::Element,
}

pub fn class<V: View>(panel: &Panel<V>) {
    panel.set_property("class", "visible");
}
