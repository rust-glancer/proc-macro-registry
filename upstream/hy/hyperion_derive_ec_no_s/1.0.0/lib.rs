use hyperion_ec_no_s::Component;

#[derive(hyperion_derive_ec_no_s::Component)]
pub struct Velocity(pub i32);

pub fn component<T: Component>(_: &T) {}
