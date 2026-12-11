#[portrait::make(name = greeting_imports, import(::std::string::String))]
pub trait Greeting {
    fn greet(&self, target: &str);
}

pub struct Recipient(String);

#[portrait::fill(@MOD_PATH(greeting_imports) portrait::delegate(String; self.0))]
impl Greeting for Recipient {}

#[portrait::fill(@MOD_PATH(greeting_imports) portrait::default)]
impl Greeting for String {}

#[portrait::derive(@MOD_PATH(greeting_imports) Greeting with portrait::derive_delegate)]
pub struct Pair {
    pub first: String,
    pub second: String,
}
