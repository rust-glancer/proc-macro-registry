build_info::build_info!(pub fn describe);

pub const SUMMARY: &str = build_info::format!("Built at {}", $.timestamp);
