use bevy_ecs::component::Component;
use bevy_seedling::prelude::{NodeLabel, PoolLabel};

#[derive(NodeLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct EffectsChain;

#[derive(PoolLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SamplePools {
    Music,
    Speech,
}

pub fn labels() -> (Box<dyn NodeLabel>, Box<dyn PoolLabel>) {
    assert!(EffectsChain::on_insert().is_some());
    assert!(SamplePools::on_remove().is_some());
    (EffectsChain.dyn_clone(), SamplePools::Music.dyn_clone())
}
