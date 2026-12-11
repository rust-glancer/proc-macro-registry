use facet::{Facet, facet_fn, fn_shape};

#[derive(Facet)]
pub struct Config {
    #[facet(rename = "public_name")]
    pub name: String,
    pub port: u16,
}

#[facet_fn]
fn add(left: i32, right: i32) -> i32 {
    left + right
}

#[facet_fn]
fn pick<T: Clone>(value: T) -> T {
    value.clone()
}

pub fn names() -> (&'static [&'static str], &'static [&'static str]) {
    (fn_shape!(add).param_names, fn_shape!(pick<u32>).param_names)
}

pub fn config_shape() -> &'static facet::Shape<'static> {
    <Config as Facet>::SHAPE
}
