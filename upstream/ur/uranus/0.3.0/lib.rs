pub const CARGO_PATH: &str = uranus::cargo_path!();
pub const MANIFEST_DIR: &str = uranus::manifest_dir!();
pub const MANIFEST_PATH: &str = uranus::manifest_path!();
pub const PACKAGE_NAME: &str = uranus::package_name!();
pub const PACKAGE_DESCRIPTION: &str = uranus::package_description!();
pub const PACKAGE_HOMEPAGE: &str = uranus::package_homepage!();
pub const PACKAGE_REPOSITORY: &str = uranus::package_repository!();
pub const PACKAGE_LICENSE: &str = uranus::package_license!();
pub const PACKAGE_LICENSE_FILE: &str = uranus::package_license_file!();
pub const PACKAGE_RUST_VERSION: &str = uranus::package_rust_version!();
pub const PACKAGE_README: &str = uranus::package_readme!();
pub const CRATE_NAME: &str = uranus::crate_name!();

pub const VERSION: &str = uranus::package_version!();
pub const PATCH: &str = uranus::package_version!(patch, str);
pub const ID: &str = uranus::package_version!(id);
pub const PRERELEASE: &str = uranus::package_version!(pre);
pub const MINOR_NUMBER: u64 = uranus::package_version!(minor, int);
