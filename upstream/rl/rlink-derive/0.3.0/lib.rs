use rlink::core::{checkpoint::CheckpointFunction, function::NamedFunction};

#[derive(rlink_derive::Function)]
pub struct Source<T>(pub T);

#[derive(rlink_derive::NamedFunction)]
pub struct Named;

#[derive(rlink_derive::CheckpointFunction)]
pub struct Saved;

pub fn name<T>(source: &Source<T>) -> &str {
    source.name()
}

pub fn checkpointed<T: CheckpointFunction>(source: T) -> T {
    source
}
