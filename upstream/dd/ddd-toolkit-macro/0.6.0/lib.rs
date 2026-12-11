use ddd_toolkit::{DomainEvent, Entity};

#[derive(DomainEvent)]
pub struct Updated;

#[derive(Entity)]
#[entity(getters)]
pub struct Post {
    #[entity(id)]
    key: u64,
    title: String,
}

pub fn key(post: &Post) -> (&u64, &String) {
    (post.id(), post.title())
}
