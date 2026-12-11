use hello_macro_derive::HelloMacro;

pub trait HelloMacro {
    fn hello_macro();
}

#[derive(HelloMacro)]
pub struct Greeting;

pub fn greet() {
    Greeting::hello_macro();
}
