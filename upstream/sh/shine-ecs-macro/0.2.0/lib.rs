use shine_ecs_macro::{EdgeComponent, EntityComponent};

#[derive(Clone, EntityComponent)]
pub struct Health(pub u32);

#[derive(Clone, EdgeComponent)]
pub enum Link {
    Inbound,
    Outbound,
}
