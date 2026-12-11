pub const REVISION: &str = git_rev::revision_string!();
pub const REVISION_U64: u64 = git_rev::revision_u64!();
pub const MAYBE_REVISION: Option<&'static str> = git_rev::try_revision_string!();
pub const MAYBE_REVISION_U64: Option<u64> = git_rev::try_revision_u64!();
