use keel_ecs::{Fragment, Observe, SystemSet};
use keel_ecs_macros::JsonSchema;

#[derive(Fragment, Observe, JsonSchema)]
#[fragment(version = 3)]
#[observe(shown_by = "score")]
pub struct Score {
    pub total: u32,
    pub high: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, SystemSet)]
pub enum Phase {
    Update,
}
