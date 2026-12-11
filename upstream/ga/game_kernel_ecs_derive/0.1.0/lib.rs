use game_kernel_ecs::ecs::component::{Component, ComponentCreationError};
use game_kernel_ecs_derive::Component;
use std::{any::Any, cell::RefCell, collections::HashMap, sync::Arc};

#[derive(Component)]
pub struct Transform {
    pub x: f32,
}

impl Transform {
    pub fn component_new(
        _: HashMap<String, Arc<dyn Any + 'static + Send + Sync>>,
    ) -> Result<Arc<RefCell<dyn Component>>, ComponentCreationError> {
        Ok(Arc::new(RefCell::new(Self { x: 0.0 })))
    }
}
