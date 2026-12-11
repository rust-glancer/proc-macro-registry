#[derive(serde_dhall::StaticType)]
pub struct Settings<T>
where
    T: Clone,
{
    pub config: Option<T>,
}

#[derive(serde_dhall::StaticType)]
pub enum Value {
    Text(String),
    Empty,
    Record { enabled: bool },
}

#[derive(serde_dhall::StaticType)]
pub struct Pair<T, U>(T, U)
where
    T: Copy + Clone,
    U: Default;
