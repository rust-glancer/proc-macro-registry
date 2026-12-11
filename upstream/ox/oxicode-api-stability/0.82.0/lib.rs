#[oxicode_api_stability::stable(since = "0.82.0")]
pub fn stable() {}

#[oxicode_api_stability::unstable(feature = "new")]
pub fn proposed() {}

#[oxicode_api_stability::internal]
pub struct Implementation;

#[oxicode_api_stability::deprecated(since = "0.82.0", note = "Use stable instead.")]
pub fn old() {}
