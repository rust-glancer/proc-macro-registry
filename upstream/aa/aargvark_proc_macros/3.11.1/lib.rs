#[derive(aargvark::Aargvark)]
pub struct Width(pub u32);

#[derive(aargvark::Aargvark)]
pub struct Command {
    #[vark(flag = "--width")]
    pub width: u32,
    #[vark(placeholder = "FILE")]
    pub path: String,
}

#[derive(aargvark::Aargvark)]
pub enum Action {
    #[vark(name = "inspect")]
    Inspect,
    Start,
}
