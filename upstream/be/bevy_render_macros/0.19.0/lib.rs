#![cfg(test)]

use bevy_ecs::error::BevyError;
use bevy_render::{
    render_graph::RenderLabel,
    render_resource::{
        AsBindGroup, RenderPipeline, RenderPipelineDescriptor, Specializer, SpecializerKey,
    },
};

#[derive(Clone, Debug, PartialEq, Eq, Hash, RenderLabel)]
struct RenderStep;

#[derive(Clone, Debug, PartialEq, Eq, Hash, SpecializerKey)]
struct RenderKey(u32);

struct ShaderSpecializer;

impl Specializer<RenderPipeline> for ShaderSpecializer {
    type Key = RenderKey;

    fn specialize(
        &self,
        key: RenderKey,
        _: &mut RenderPipelineDescriptor,
    ) -> Result<RenderKey, BevyError> {
        Ok(key)
    }
}

struct DefaultSpecializer;

impl Specializer<RenderPipeline> for DefaultSpecializer {
    type Key = ();

    fn specialize(&self, key: (), _: &mut RenderPipelineDescriptor) -> Result<(), BevyError> {
        Ok(key)
    }
}

#[derive(Specializer)]
#[specialize(RenderPipeline)]
struct Combined {
    #[key(default)]
    fallback: DefaultSpecializer,
    pipeline: ShaderSpecializer,
}

#[derive(AsBindGroup)]
#[bind_group_data(RenderKey)]
struct Material {
    #[uniform(0)]
    field: u32,
}

impl From<&Material> for RenderKey {
    fn from(material: &Material) -> RenderKey {
        Self(material.field)
    }
}

#[test]
fn render_derives_expose_the_selected_key_and_data() {
    fn require_key<T: Specializer<RenderPipeline, Key = RenderKey>>() {}
    fn require_data<T: AsBindGroup<Data = RenderKey>>() {}

    let _: Box<dyn RenderLabel> = RenderStep.dyn_clone();
    assert!(RenderKey::IS_CANONICAL);
    require_key::<Combined>();
    require_data::<Material>();
}

mod extract;
