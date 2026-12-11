use cryptraits_macros::Error;

#[derive(Debug, Error)]
pub struct Failure;

impl core::fmt::Display for Failure {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("failed")
    }
}

impl std::error::Error for Failure {}
