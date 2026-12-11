use legion::systems::{CommandBuffer, Runnable};

#[legion::system]
pub fn tick() {}

#[legion::system]
pub fn update(_cmd: &mut CommandBuffer, #[state] count: &mut u32, #[resource] enabled: &bool) {
    if *enabled {
        *count += 1;
    }
}

pub struct Widget(u32);

#[legion::system(for_each)]
#[filter(legion::maybe_changed::<Widget>())]
pub fn visit(value: &mut Widget) {
    value.0 += 1;
}

pub fn signatures() -> (impl Runnable, impl Runnable, impl Runnable) {
    (tick_system(), update_system(3), visit_system())
}

#[legion::system(ctor = "schedule_cleanup")]
fn cleanup() {}

pub fn custom_signature() -> impl Runnable {
    schedule_cleanup()
}
