use gpui_x_util_macros::{line_endings, path, uri};

pub const PATH: &str = path!("/tmp/example");
pub const URI: &str = uri!("file:///tmp/example");
pub const CONTENT: &str = line_endings!(
    "first
second"
);

#[gpui_x_util_macros::perf(important, weight = 30)]
fn shape() {
    assert!(!CONTENT.is_empty());
}
