#[disable_macro::disable]
struct Disabled;

pub struct Disabled;

#[disable_macro::disable(reason = "temporary")]
pub fn removed() {}

pub fn removed() {}
