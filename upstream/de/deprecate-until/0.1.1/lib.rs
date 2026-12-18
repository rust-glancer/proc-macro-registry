//! The macro preserves an obsolete API until the configured caller version.

#[deprecate_until::deprecate_until(note = "use replacement", remove = ">= 1.0", since = "0.0.0")]
pub fn obsolete() -> bool {
    replacement()
}

pub fn replacement() -> bool {
    true
}

#[test]
#[allow(deprecated)]
fn the_old_api_remains_available_before_the_removal_version() {
    assert_eq!(obsolete(), replacement());
}
