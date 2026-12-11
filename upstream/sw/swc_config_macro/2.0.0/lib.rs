use swc_config::merge::Merge;

#[derive(Merge)]
pub struct Settings {
    pub name: Option<String>,
    pub size: Option<u32>,
}
