pub const LOWER: &str = const_str::convert_case!(lower, "ABC");
pub const FORMATTED: &str = const_str::format!("sample {}", 5);
pub const HEADER: &str = const_str::verified_header_name!("x-sample");
pub const PATTERN: &str = const_str::verified_regex!("[a-z]+");

pub fn check_match() {
    const_str::regex_assert_match!("[a-z]+", "sample");
}
