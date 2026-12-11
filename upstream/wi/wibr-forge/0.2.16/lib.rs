pub const LIMIT: u16 = 12;

#[derive(wibr::New)]
pub struct Pair<T>
where
    T: Clone,
{
    pub first: T,
    pub second: T,
}

#[derive(wibr::Make)]
pub struct Config {
    pub name: String,
    #[None]
    pub port: Option<u16>,
    #[Some(crate::LIMIT)]
    pub limit: u16,
}

#[derive(wibr::MakeFull)]
#[Fn(build)]
pub struct Calculated {
    pub base: u16,
    #[Functional({ base + 1 })]
    pub next: u16,
}
