use bevy_enhanced_input::prelude::{ActionOutput, InputAction};

#[derive(InputAction)]
#[action_output(bool)]
pub struct Jump;

#[derive(InputAction)]
#[action_output(T)]
pub struct Select<T: ActionOutput + 'static>(core::marker::PhantomData<T>);
