use dlopen::{
    symbor::{SymBorApi, Symbol},
    wrapper::{WrapperApi, WrapperMultiApi},
};
use dlopen_derive::{SymBorApi, WrapperApi, WrapperMultiApi};

#[derive(WrapperApi)]
pub struct Api<'a> {
    #[dlopen_name = "c_next"]
    next: unsafe extern "C" fn(value: i32) -> i32,
    current: &'a mut i32,
}

#[derive(WrapperMultiApi)]
pub struct Multi<'a> {
    pub required: Api<'a>,
    pub optional: Option<Api<'a>>,
}

#[derive(SymBorApi)]
pub struct Borrowed<'lib> {
    pub entry: Symbol<'lib, unsafe extern "C" fn()>,
}

pub fn wrapper_types(api: &mut Api<'_>) {
    let _: i32 = unsafe { api.next(0) };
    let _: &i32 = api.current();
    let _: &mut i32 = api.current_mut();
}
