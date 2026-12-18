use typst_library::foundations::{
    Cast as StringCast, NativeElement, NativeFunc, NativeScope, NativeType,
};
use typst_macros::{cast, elem, func, scope, time, ty};
use typst_syntax::Span;

/// Typst modes.
#[derive(StringCast)]
pub enum Mode {
    #[string("automatic")]
    Auto,
    Manual,
}

/// Included integer.
pub struct Channel(i64);

cast! {
    Channel,
    n: i64 => Self(n),
}

/// A lightweight Typst type.
#[ty(cast, name = "marker")]
pub struct Marker;

#[scope]
impl Marker {
    const ENABLED: bool = true;
}

/// Doubles a number.
#[func]
pub fn double(n: i64) -> i64 {
    n * 2
}

/// Stores a count.
#[elem]
pub struct CountElem {
    #[required]
    pub count: i64,
}

#[time(name = "scoped", span = span)]
pub fn scoped(span: Span) -> bool {
    true
}

#[test]
fn callers_can_use_the_generated_typst_traits() {
    fn conversion<T: typst_library::foundations::FromValue>() {}
    conversion::<Mode>();
    conversion::<Channel>();
    let _: &'static typst_library::foundations::NativeTypeData = Marker::data();
    let _: typst_library::foundations::Scope = Marker::scope();
    let _: &'static typst_library::foundations::NativeFuncData = double::data();
    let _: typst_library::foundations::Element = CountElem::ELEM;
    let _: CountElem = CountElem::new(7);
}
