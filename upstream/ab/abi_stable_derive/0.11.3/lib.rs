use abi_stable::library::{LibHeader, RootModule};
use abi_stable::prefix_type::PrefixTypeTrait;
use abi_stable::sabi_types::VersionStrings;
use abi_stable::{GetStaticEquivalent, StableAbi};

#[repr(C)]
#[derive(StableAbi)]
pub struct Pair {
    pub one: u32,
    pub two: u32,
}

#[derive(GetStaticEquivalent)]
pub struct Borrowed<'a>(&'a str);

#[abi_stable::sabi_extern_fn(no_early_return)]
pub fn increment(value: u32) -> u32 {
    value + 1
}

#[repr(C)]
#[derive(StableAbi)]
#[sabi(kind(Prefix(prefix_ref = RootRef)))]
pub struct Root {
    #[sabi(last_prefix_field)]
    pub increment: extern "C" fn(u32) -> u32,
}

impl RootModule for RootRef {
    abi_stable::declare_root_module_statics! {RootRef}

    const BASE_NAME: &'static str = "witness";
    const NAME: &'static str = "witness";
    const VERSION_STRINGS: VersionStrings = abi_stable::package_version_strings!();
}

#[abi_stable::export_root_module]
pub fn root() -> RootRef {
    Root { increment }.leak_into_prefix()
}

pub fn header() -> &'static LibHeader {
    &abi_stable::get_root_module_static!()
}
