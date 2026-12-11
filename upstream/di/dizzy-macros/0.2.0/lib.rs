#[derive(dizzy::DstNewtype)]
#[repr(transparent)]
#[dizzy(invariant = str::is_ascii)]
#[dizzy(getter = pub const get)]
#[dizzy(constructor = pub new)]
pub struct AsciiStr(str);
