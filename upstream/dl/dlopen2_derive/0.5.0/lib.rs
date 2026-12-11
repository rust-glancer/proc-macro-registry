use dlopen2::symbor::{Ref, SymBorApi};
use dlopen2::wrapper::{WrapperApi, WrapperMultiApi};

#[derive(WrapperApi)]
pub struct Base<'a> {
    #[dlopen2_name = "display"]
    message: Option<extern "C" fn(value: u32) -> i32>,
    counter: &'a mut u32,
}

#[derive(WrapperMultiApi)]
pub struct Combined<'a> {
    pub base: Base<'a>,
}

#[derive(SymBorApi)]
pub struct Borrowed<'a> {
    #[dlopen2_name = "counter"]
    pub value: Ref<'a, u32>,
}

pub fn wrapper_access(api: &mut Combined<'_>) -> bool {
    *api.base.counter_mut() = 3;
    api.base.has_message()
}
