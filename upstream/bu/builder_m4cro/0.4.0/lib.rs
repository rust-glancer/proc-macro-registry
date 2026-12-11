#[derive(builder_m4cro::Builder)]
pub struct Request {
    pub label: String,
    pub retries: Option<u32>,
    pub time: u64,
}

#[derive(Default, builder_m4cro::BuilderFromDefault)]
pub struct Settings {
    pub title: Option<std::string::String>,
    pub enabled: bool,
}

pub fn request() -> Result<Request, String> {
    Request::builder().label("demo").time(3).retries(2).build()
}

pub fn settings() -> Settings {
    Settings::builder().title("demo").build()
}
