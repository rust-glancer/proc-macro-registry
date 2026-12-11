use starlark::StarlarkPagable;
use starlark::any::ProvidesStaticType;
use starlark::values::type_repr::StarlarkTypeRepr;
use starlark::values::{
    AllocFrozenValue, AllocValue, Freeze, NoSerialize, StarlarkAttrs, StarlarkValue, Trace,
    UnpackValue, starlark_attrs, starlark_value,
};

#[derive(Trace, ProvidesStaticType)]
pub struct Snapshot<'v> {
    val: starlark::values::Value<'v>,
}

#[derive(Freeze)]
pub struct Owned<T>(T);

#[derive(AllocValue, AllocFrozenValue)]
pub enum Choice {
    Count(i32),
    Name(String),
}

#[derive(
    allocative::Allocative, Debug, NoSerialize, ProvidesStaticType, StarlarkAttrs, StarlarkPagable,
)]
pub struct Options {
    title: String,
    #[starlark(skip)]
    internal: bool,
}

impl std::fmt::Display for Options {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.title)
    }
}

starlark::starlark_simple_value!(Options);

#[starlark_value(type = "options")]
impl<'v> StarlarkValue<'v> for Options {
    starlark_attrs!();
}

#[derive(StarlarkTypeRepr, UnpackValue)]
pub struct Integer(i32);

pub fn options_type() -> &'static str {
    <Options as StarlarkValue<'static>>::TYPE
}
