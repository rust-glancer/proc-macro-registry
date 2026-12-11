cps::include!(@_cps |:| |:| ({"fixture.rs"}, {"fixture.rs"}) |);

pub const CONCATENATED: &str = cps::concat!(@_cps |:| |:| ({"value ", 42}, {"value ", 42}) |);
pub const NAME: &str = cps::stringify!(@_cps |:| |:| ({Value}, {Value}) |);
pub const SOURCE: &str = cps::include_str!(@_cps |:| |:| ({"fixture.rs"}, {"fixture.rs"}) |);
