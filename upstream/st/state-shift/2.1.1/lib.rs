use state_shift::type_state;

#[type_state(states = (Initial, Ready), slots = (Initial))]
pub struct Builder {
    pub path: String,
}

pub fn make_builder() -> Builder<Ready> {
    Builder {
        path: "example".to_owned(),
        _state: core::marker::PhantomData,
    }
}
