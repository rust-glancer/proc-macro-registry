use bindman::track_cpp_api;

#[track_cpp_api("reader.h", class = "Reader", ignore = ["reset_cache"])]
pub mod reader {
    pub fn count() -> u8 {
        1
    }
}

#[track_cpp_api(("one.h", namespace = "engine"), ("two.h", prefix = "api_"),)]
pub mod api {
    pub fn count() -> u8 {
        2
    }
}

pub fn witness() -> u8 {
    reader::count() + api::count()
}
