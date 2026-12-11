#![allow(dead_code)]

use refineable::Refineable;

#[derive(Clone, Refineable)]
#[refineable(Debug)]
pub struct Color {
    pub red: u8,
}

#[derive(Clone, zed_derive_refineable::Refineable)]
pub struct Style {
    pub size: u32,
    pub name: Option<String>,
    #[refineable]
    pub color: Color,
}

fn empty() -> bool {
    refineable::IsEmpty::is_empty(&StyleRefinement::default())
}

fn shape() -> Style {
    let refinement = StyleRefinement {
        size: Some(1),
        name: Some("base".to_owned()),
        color: ColorRefinement { red: Some(200) },
    };
    refinement.into()
}
