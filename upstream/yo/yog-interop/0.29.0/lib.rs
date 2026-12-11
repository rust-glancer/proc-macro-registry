use yog_interop::{bench, nanite};

#[nanite("example.Widget")]
pub struct Widget;

#[bench]
fn bench_widget() {}
