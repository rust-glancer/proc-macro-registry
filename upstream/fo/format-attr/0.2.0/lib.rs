use format_attr::{DebugAttr, DisplayAsDebug, DisplayAttr};

#[derive(DisplayAttr, DebugAttr)]
#[fmt("value = {}", self.0)]
#[fmt_debug("Score({})", self.0)]
pub struct Score(pub u32);

#[derive(Debug, DisplayAsDebug)]
pub struct Message(pub String);
