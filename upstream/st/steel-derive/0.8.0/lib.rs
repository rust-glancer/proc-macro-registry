pub use steel::{parser, rerrs, rvals, steel_vm, stop};
use steel::{steel_vm::builtin::BuiltInModule, SteelVal};
use steel_derive::{
    _Steel as Internal, cross_platform_fn as PlatformFn, custom_function as CustomFunction,
    define_module as DefineModule, function as Function, internal_steel_quote as InternalQuote,
    native as Native, native_mut as NativeMut, Steel as Registered,
};

#[derive(Registered, PartialEq)]
#[steel(equality)]
pub struct Record {
    pub value: isize,
}

#[derive(Internal)]
pub enum Flag {
    On,
    Off,
}

#[Native(name = "noop", arity = "Exact(0)")]
fn noop(_args: &[SteelVal]) -> rvals::Result<SteelVal> {
    Ok(SteelVal::Void)
}

#[NativeMut(name = "touch", arity = "Exact(0)")]
fn touch(_args: &mut [SteelVal]) -> rvals::Result<SteelVal> {
    Ok(SteelVal::Void)
}

#[Function(name = "add-one")]
fn plus_one(value: isize) -> isize {
    value + 1
}

#[CustomFunction(name = "signed")]
fn signed(value: isize) -> isize {
    value
}

#[DefineModule(name = "demo")]
/// Module used to check the public builder.
fn module() -> BuiltInModule {
    BuiltInModule::new("demo")
}

#[PlatformFn]
fn platform_echo(value: u32) -> u32 {
    value
}

#[test]
fn generated_entry_points_have_the_expected_types() {
    let mut module = module();
    Record::register_type(&mut module);
    Flag::register_enum_variants(&mut module);
    assert!(matches!(
        steel_plus_one(&[SteelVal::IntV(1)]),
        Ok(SteelVal::IntV(2))
    ));
    assert!(matches!(
        steel_signed(&[SteelVal::IntV(1)]),
        Ok(SteelVal::IntV(1))
    ));
    assert_eq!(platform_echo(2), 2);
    assert!(InternalQuote!(42).is_ok());
}
