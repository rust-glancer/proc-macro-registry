use frender::prelude::*;

def_props! {
    pub struct CardProps {
        pub title?: String,
    }
}

def_props! {
    pub struct RequiredProps {
        pub title: String,
    }
}

#[component]
pub fn Card(props: &CardProps) -> frender::react::Element {
    let _ = &props.title;
    unimplemented!()
}

#[frender_macros::custom_element]
pub struct Icon;

pub fn card() -> frender::react::Element {
    rsx!(<crate::Card />)
}

pub const PROPERTY: &str = frender_macros::snake_to_camel!("tab_index");
pub const IDENT_PROPERTY: &str = frender_macros::ident_snake_to_camel!(tab_index);
