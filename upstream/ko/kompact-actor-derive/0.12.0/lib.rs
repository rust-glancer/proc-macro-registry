use kompact::prelude::*;

#[derive(ComponentDefinition, Actor)]
pub struct Worker {
    ctx: ComponentContext<Self>,
}

ignore_lifecycle!(Worker);
