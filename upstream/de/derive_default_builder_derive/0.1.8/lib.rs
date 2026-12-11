use derive_default_builder::DefaultBuilder;

#[derive(DefaultBuilder)]
pub struct Profile {
    pub name: String,
    pub score: Option<u32>,
}

#[derive(DefaultBuilder)]
pub struct Wrapper<T: Default> {
    pub value: T,
}

pub fn example() -> Profile {
    Profile::builder().name("Ada").score(42u32).build()
}

pub fn generic() -> Wrapper<u64> {
    Wrapper::builder().value(42u64).build()
}
