#[derive(ocaml::FromValue, ocaml::ToValue)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[ocaml::func]
pub fn next(value: ocaml::Int) -> ocaml::Int {
    value + 1
}

#[ocaml::bytecode_func]
pub fn increment(value: ocaml::Int) -> ocaml::Int {
    value + 1
}

#[ocaml::native_func]
pub fn identity(value: ocaml::Value) -> ocaml::Value {
    value
}
