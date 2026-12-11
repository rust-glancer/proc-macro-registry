use cw_migrate_error_derive::cw_migrate_invalid_version_error;
use semver::Version;

#[cw_migrate_invalid_version_error]
#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("missing")]
    Missing,
}

pub fn invalid_version(new_version: Version, current_version: Version) -> Error {
    Error::MigrateInvalidVersion {
        new_version,
        current_version,
    }
}

#[cw_migrate_invalid_version_error]
#[derive(Debug, thiserror::Error)]
enum DefaultError<T: core::fmt::Debug = u32> {
    #[error("unexpected value")]
    Value(T),
}

pub fn with_default() -> DefaultError {
    DefaultError::Value(3)
}
