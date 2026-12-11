use bevy_ecs::prelude::{Component, Query};
use bevy_trait_query::queryable;

#[queryable]
pub trait Label {
    fn label(&self) -> &str;
}

#[derive(Component)]
pub struct Name(String);

impl Label for Name {
    fn label(&self) -> &str {
        &self.0
    }
}

pub fn query_labels(query: Query<&dyn Label>) {
    for labels in &query {
        for label in labels {
            let _ = label.label();
        }
    }
}
