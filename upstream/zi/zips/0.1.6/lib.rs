use zips::{zip, zip_result};

pub fn combine(a: Option<u32>, b: Option<&str>) -> Option<(u32, &str)> {
    zip!(a, b)
}

pub fn combine_results(a: Result<u32, ()>, b: Result<&str, ()>) -> Option<(u32, &str)> {
    zip_result!(a, b)
}
