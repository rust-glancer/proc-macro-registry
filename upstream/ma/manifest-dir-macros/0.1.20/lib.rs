use manifest_dir_macros as manifest;

pub const MANIFEST: &str = manifest::file_relative_path!("Cargo.toml");
pub const DIRECTORY: &str = manifest::directory_path!(".");
pub const FOLDER: &str = manifest::get_parent!("config", "preferences.toml");
pub const EXTENSION: &str = manifest::get_extension!("config", "preferences.toml");
pub const MIME_TYPE: &str = manifest::mime_guess!("example.txt");
pub const FALLBACK: &str = manifest::get_extension!(default = "text", "README");

#[cfg(unix)]
pub const ROOT: &str = manifest::directory_absolute_path!("/");
