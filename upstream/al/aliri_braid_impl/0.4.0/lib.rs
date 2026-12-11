use aliri_braid::{braid, braid_ref};

#[braid]
pub struct Project;

#[braid_ref]
pub struct ProjectKey;

pub fn project(value: &str) -> Project {
    value.into()
}

pub fn project_key(value: &str) -> &ProjectKey {
    ProjectKey::from_str(value)
}

pub fn project_name(key: &ProjectKey) -> &str {
    key.as_str()
}
