#[ghost::phantom]
#[derive(Copy, Clone)]
pub struct Token<T: ?Sized>;

pub fn token() -> Token<str> {
    Token::<str>.clone()
}

#[ghost::phantom]
pub struct Lifetime<#[contra] 'a>;

pub fn widen<'a>(value: Lifetime<'a>) -> Lifetime<'static> {
    value
}

#[ghost::phantom]
pub struct Marker<'a, T>;

pub fn lifetime_marker<'a>() -> Marker<'a, u32> {
    Marker
}
