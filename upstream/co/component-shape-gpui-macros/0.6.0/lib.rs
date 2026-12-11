use component_shape_gpui_macros::{GpuiComponentShape, component_shape};

pub struct InputState;

impl InputState {
    fn new(_window: &mut gpui_kit::Window, _cx: &mut gpui_kit::Context<'_, Self>) -> Self {
        Self
    }
}

#[derive(GpuiComponentShape)]
#[gpui_component_shape(state = InputState, value = String)]
pub struct Input;

component_shape! {
    pub struct LocalInput {
        type State = InputState;
    }
}
