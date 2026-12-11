use bevy::reflect::Reflect;
use leafwing_input_manager::prelude::{Actionlike, InputControlKind, serde_typetag};

#[derive(Debug, Clone, Eq, PartialEq, Hash, Reflect, Actionlike)]
#[actionlike(Axis)]
pub enum Action {
    Zoom,
    #[actionlike(DualAxis)]
    Pan,
}

pub trait Input {}

#[derive(serde::Deserialize)]
pub struct Control;

#[serde_typetag]
impl Input for Control {}

pub fn kind() -> InputControlKind {
    Action::Pan.input_control_kind()
}
