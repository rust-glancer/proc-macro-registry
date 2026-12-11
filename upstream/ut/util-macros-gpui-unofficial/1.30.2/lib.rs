pub const PATH: &str = util_macros_gpui_unofficial::path!("/tmp/link.txt");
pub const URI: &str = util_macros_gpui_unofficial::uri!("file:///tmp/link.txt");
pub const LINES: &str = util_macros_gpui_unofficial::line_endings!("first\nsecond");

#[util_macros_gpui_unofficial::perf(important, iterations = 10)]
fn measure() {
    assert_eq!(LINES.lines().count(), 2);
}
