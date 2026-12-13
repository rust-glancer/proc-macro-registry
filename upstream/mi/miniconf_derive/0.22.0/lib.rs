use miniconf::{Tree, TreeSchema};

#[derive(Tree)]
pub struct Settings {
    #[tree(rename = "exposed")]
    pub value: u32,
    #[tree(skip)]
    pub hidden: u32,
}

pub const SCHEMA: &miniconf::Schema = Settings::SCHEMA;

#[derive(TreeSchema)]
pub struct Adapted {
    #[tree(with = miniconf::leaf)]
    pub value: u32,
}
