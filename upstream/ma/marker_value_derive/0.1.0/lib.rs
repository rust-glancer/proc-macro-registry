use marker_value::MarkerValue;

#[derive(MarkerValue)]
#[marker_value(val = 42, ty = u16)]
pub struct Port;

#[derive(MarkerValue)]
pub struct Count<const N: usize>;

pub const VALUE: usize = Count::<4>::VALUE;

#[derive(MarkerValue)]
#[marker_value(val = false)]
pub struct Disabled;
