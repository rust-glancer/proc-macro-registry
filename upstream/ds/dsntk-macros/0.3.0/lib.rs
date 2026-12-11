use dsntk_common::Uri;
use dsntk_feel::Name;
use dsntk_model::{
    BusinessContextElement, DmnElement, DmnId, Expression, ExtensionAttribute, ExtensionElement,
    NamedElement,
};

#[dsntk_macros::named_element]
#[dsntk_macros::dmn_element]
#[dsntk_macros::business_context_element]
pub struct ModelItem {
    pub value: u64,
}

#[dsntk_macros::expression]
pub struct Literal {
    pub text: String,
}

pub trait ToErrorMessage {
    fn message(self) -> String;
}

#[derive(dsntk_macros::ToErrorMessage)]
pub struct Invalid(pub String);

pub fn info<'a>(item: &'a ModelItem, expression: &Literal) -> (&'a str, Option<&'a String>, bool) {
    (item.name(), item.opt_id(), expression.type_ref().is_some())
}
