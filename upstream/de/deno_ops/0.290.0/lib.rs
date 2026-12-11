#[deno_core::op2]
pub fn op_read() -> Option<u32> {
    Some(1)
}

#[deno_core::op2(fast)]
pub fn op_double(input: u32) -> u32 {
    2 * input
}

pub const READ: deno_core::OpDecl = op_read();
pub const DOUBLE: deno_core::OpDecl = op_double();

#[repr(C)]
#[derive(deno_core::CppgcBase)]
pub struct Root {
    _value: u8,
}

unsafe impl deno_core::GarbageCollected for Root {
    fn trace(&self, _: &mut deno_core::v8::cppgc::Visitor) {}

    fn get_name(&self) -> &'static std::ffi::CStr {
        c"Root"
    }
}

#[repr(C)]
#[derive(deno_core::CppgcInherits, deno_core::CppgcBase)]
#[cppgc_inherits_from(Root)]
pub struct Leaf {
    root: Root,
    _extra: u8,
}

unsafe impl deno_core::GarbageCollected for Leaf {
    fn trace(&self, _: &mut deno_core::v8::cppgc::Visitor) {}

    fn get_name(&self) -> &'static std::ffi::CStr {
        c"Leaf"
    }
}

const fn require_inheritance<D: deno_core::cppgc::Inherits<B>, B: deno_core::cppgc::Base>() {}

const _: () = require_inheritance::<Leaf, Root>();

#[derive(deno_core::FromV8, deno_core::ToV8)]
pub struct Data {
    pub number: u8,
}

#[derive(deno_core::WebIDL)]
#[webidl(dictionary)]
pub struct Options {
    pub enabled: bool,
}

#[derive(deno_core::WebIDL)]
#[webidl(enum)]
pub enum Mode {
    Fast,
    Safe,
}

pub fn labels() -> (&'static str, &'static str) {
    (Mode::Fast.as_str(), Mode::Safe.as_str())
}

fn require_conversions<'a, T>()
where
    T: deno_core::FromV8<'a, Error = deno_error::JsErrorBox>
        + deno_core::ToV8<'a, Error = deno_error::JsErrorBox>,
{
}

fn require_webidl<'a, T: deno_core::webidl::WebIdlConverter<'a, Options = ()>>() {}

const _: fn() = require_conversions::<Data>;
const _: fn() = require_webidl::<Options>;
const _: fn() = require_webidl::<Mode>;

#[deno_core::op2]
pub async fn op_fetch(id: u32) -> u32 {
    id + 1
}

pub const FETCH: deno_core::OpDecl = op_fetch();
