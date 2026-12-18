use marine_timestamp_macro::build_timestamp;

build_timestamp!();

pub const BUILD_TIME: &str = __M_SDK_BUILD_TIME;
