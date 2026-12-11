use trait_aliases::trait_aliases;

trait_aliases! {
    pub trait Shared = Send + Sync + 'static;
    pub trait Duplicate = std::clone::Clone;
}

pub fn witness(value: impl Shared + Duplicate) -> impl Clone {
    value.clone()
}
