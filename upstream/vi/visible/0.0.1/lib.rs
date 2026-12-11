mod model {
    #[visible::StructFields(pub(crate))]
    pub struct Pair<T> {
        pub first: T,
        second: usize,
    }

    #[visible::StructFields(pub)]
    pub struct Wrap(pub(crate) u32, String);
}

pub fn pair<T>(first: T, second: usize) -> model::Pair<T> {
    model::Pair { first, second }
}

pub fn wrap() -> model::Wrap {
    model::Wrap(0, String::new())
}

#[visible::StructFields(pub(crate))]
pub struct Bounded<T: Clone = u32>
where
    T: Copy,
{
    value: T,
}

pub fn bounded() -> Bounded {
    Bounded { value: 3 }
}
