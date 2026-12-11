use derive_ex::{derive_ex, Ex};

#[derive(Ex)]
#[derive_ex(Clone, Default, Debug)]
pub struct Settings {
    #[default(default_port())]
    pub port: u16,
}

fn default_port() -> u16 {
    8000
}

#[derive_ex::derive_ex(Deref, DerefMut)]
pub struct Wrapper<T>(T);

pub fn wrapper() -> Wrapper<String> {
    let mut wrapper = Wrapper(String::from("hello"));
    wrapper.push('!');
    wrapper
}

#[derive(derive_ex::Ex)]
#[derive_ex(PartialEq, Eq, PartialOrd, Ord)]
pub struct Rank(u32);

pub fn compare(left: &Rank, right: &Rank) -> core::cmp::Ordering {
    left.cmp(right)
}
