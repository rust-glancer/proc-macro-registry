pub trait QuerioInput {
    fn querio_input(&self) -> String;
}

pub trait QuerioOutput {
    const QUERIO_OUTPUT: &'static str;
}

#[derive(querio_redisgraph::QuerioRGInput)]
pub struct Input {
    pub label: String,
    #[querio(ignore)]
    pub cache: String,
}

#[derive(querio_redisgraph::QuerioRGOutput)]
pub struct Output {
    pub label: String,
    pub count: u64,
}

#[derive(querio_redisgraph::QuerioRGOutputJson)]
pub struct JsonOutput {
    pub label: String,
    pub count: u64,
}
