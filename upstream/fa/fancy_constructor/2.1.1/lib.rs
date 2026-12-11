use fancy_constructor::new;

#[derive(new)]
#[new(name(construct), bounds(T: Clone))]
pub struct Options<T> {
    #[new(into)]
    pub input: T,
    #[new(clone)]
    pub label: String,
    #[new(default)]
    pub flag: bool,
}

#[derive(new)]
#[new(const_fn, vis())]
pub struct Port(u16);

#[derive(new)]
#[new(default)]
pub struct Flags {
    #[new(default)]
    pub enabled: bool,
}

pub const DEFAULT_PORT: Port = Port::new(80);

pub fn options(label: &String) -> Options<String> {
    Options::construct("example", label)
}
