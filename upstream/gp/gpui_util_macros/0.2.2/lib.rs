pub const PATH: &str = gpui_util_macros::path!("/tmp/link.txt");
pub const URI: &str = gpui_util_macros::uri!("file:///tmp/link.txt");
pub const LINES: &str = gpui_util_macros::line_endings!("first\nsecond");

#[gpui_util_macros::perf(important, iterations = 10)]
fn measure() {
    assert_eq!(LINES.lines().count(), 2);
}
