use real_c_string::{real_c_string, real_c_wstring};

pub const NARROW: *const i8 = real_c_string!("café");
pub const WIDE: *const i16 = real_c_wstring!("Привет");
