use roxygen::{parameters_section, roxygen};

#[roxygen]
/// Draws one frame.
#[parameters_section]
/// Uses integer coordinates.
pub fn draw(#[doc = "Horizontal position."] x: i32, scale: u32) -> i32 {
    x * scale as i32
}

#[roxygen]
pub fn duplicate<#[doc = "The item type."] T: Clone>(value: T) -> (T, T) {
    (value.clone(), value)
}
