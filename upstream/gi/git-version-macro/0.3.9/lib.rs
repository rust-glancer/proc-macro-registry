use git_version::{git_submodule_versions as modules, git_version as version};

const FALLBACK: &str = "unknown";

pub const VERSION: &str = version!(prefix = "v", fallback = FALLBACK);

pub fn module_versions() -> &'static [(&'static str, &'static str)] {
    &modules!(args = ["--always"], fallback = FALLBACK)
}
