use merge_hashmap::Merge;
use std::collections::HashMap;

#[derive(Merge)]
#[merge(strategy = merge_hashmap::hashmap::overwrite)]
pub struct Settings {
    pub defaults: HashMap<String, String>,

    #[merge(strategy = merge_hashmap::hashmap::ignore)]
    pub overrides: HashMap<String, String>,

    #[merge(skip)]
    pub label: String,
}

pub fn merge_settings(left: &mut Settings, right: Settings) {
    left.merge(right);
}
