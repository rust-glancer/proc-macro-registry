#![cfg(test)]

use bevy_material::labels::{DrawFunctionLabel, ShaderLabel};

#[derive(Clone, Debug, PartialEq, Eq, Hash, ShaderLabel)]
struct Variant<T: Clone>(T);

#[derive(Clone, Debug, PartialEq, Eq, Hash, DrawFunctionLabel)]
enum Draw {
    Outline,
}

#[test]
fn material_labels_create_trait_objects() {
    let _: Box<dyn ShaderLabel> = Variant(1_u32).dyn_clone();
    let _: Box<dyn DrawFunctionLabel> = Draw::Outline.dyn_clone();
}
