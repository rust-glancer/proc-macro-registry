use cfg_vis::{cfg_vis, cfg_vis_fields};

#[cfg_vis(windows, pub(crate))]
#[cfg_vis(unix, pub)]
fn number() -> u32 {
    2
}

#[cfg_vis_fields]
pub struct Object {
    #[cfg_vis(windows, pub)]
    #[cfg_vis(unix, pub(crate))]
    value: u32,
}

pub fn make() -> Object {
    Object { value: number() }
}

pub fn value(object: &Object) -> u32 {
    object.value
}
