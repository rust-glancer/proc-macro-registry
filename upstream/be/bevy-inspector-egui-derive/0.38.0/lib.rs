#![cfg(test)]

use bevy_inspector_egui::inspector_options::std_options::NumberDisplay;
use bevy_inspector_egui::prelude::*;
use bevy_reflect::{CreateTypeData, Reflect};

const MIN: f32 = 0.0;

#[derive(Reflect, InspectorOptions)]
#[reflect(InspectorOptions)]
struct Volume {
    #[inspector(min = MIN, max = 1.0, display = NumberDisplay::Slider)]
    gain: f32,
}

#[test]
fn inspector_options_are_registered_type_data() {
    let _: InspectorOptions = <InspectorOptions as CreateTypeData<Volume>>::create_type_data(());
}
