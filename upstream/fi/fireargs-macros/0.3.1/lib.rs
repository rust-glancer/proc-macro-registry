#[fireargs::argument(default = 3)]
pub struct Count(pub u32);

#[fireargs::option(default = Short)]
pub enum Format {
    Full,
    Short,
}

#[fireargs::input]
pub struct Params {
    pub count: Count,
    pub format: Format,
    #[fireargs(default = 4)]
    pub retries: u32,
}

#[fireargs::output]
pub struct Data {
    pub short_title: String,
    pub count: Option<u32>,
}

pub fn shape() -> (u32, Format) {
    (*Count::default(), Format::default())
}
