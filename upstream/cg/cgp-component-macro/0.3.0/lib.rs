use cgp::prelude::{DelegateComponent, HasComponents, ProvideType, UseType, WithProvider};
use cgp_component_macro::{cgp_type, delegate_components};

cgp_type!(Message: Clone + Send);

pub struct App;
pub struct Components;

impl HasComponents for App {
    type Components = Components;
}

delegate_components!(Components {
    MessageTypeComponent: UseType<String>,
});

pub fn message(value: MessageOf<App>) -> String {
    value
}

pub trait Marker {}

cgp_component_macro::for_each_replace! {
    [u8, u16],
    |Value| { impl Marker for Value {} }
}

pub const TYPES: &str = cgp_component_macro::replace_with! {
    [u8, u16],
    |Types| { stringify!(Types) }
};
