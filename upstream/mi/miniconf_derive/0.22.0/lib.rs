use miniconf::{Tree, TreeSchema};

#[derive(Tree)]
pub struct Settings {
    #[tree(rename = "exposed")]
    pub value: u32,
    #[tree(skip)]
    pub hidden: u32,
}

pub const SCHEMA: &miniconf::Schema = Settings::SCHEMA;
