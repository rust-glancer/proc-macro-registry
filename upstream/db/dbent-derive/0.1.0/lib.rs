use dbent::{Entity, Key, Label};

#[derive(Entity, Label)]
pub struct Item {
    pub id: Key<u64>,
    #[label]
    pub name: String,
}
