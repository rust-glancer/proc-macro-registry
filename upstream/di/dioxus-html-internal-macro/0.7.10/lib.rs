#![allow(non_upper_case_globals)]

use dioxus_core::{HasAttributes, IntoAttributeValue};
use dioxus_html_internal_macro::impl_extension_attributes;

mod global_attributes {
    pub const id: (&str, Option<&str>, bool) = ("id", None, false);
    pub const class: (&str, Option<&str>, bool) = ("class", None, false);
}

mod svg_attributes {
    pub const view_box: (&str, Option<&str>, bool) = ("viewBox", None, false);
}

impl_extension_attributes! { global_attributes { id, class } }
impl_extension_attributes! { svg_attributes { view_box } }
