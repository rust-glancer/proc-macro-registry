#[meowtonin::byond_fn]
pub fn sum(left: f32, right: f32) -> f32 {
    left + right
}

#[meowtonin::byond_fn]
pub fn slow_add(left: f32, callee: meowtonin::sync::ByondCallee) {
    callee.spawn(move || left + 1.0);
}
