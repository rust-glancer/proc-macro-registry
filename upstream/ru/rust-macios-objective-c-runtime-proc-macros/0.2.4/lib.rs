use rust_macios::objective_c_runtime::{id, msg_send, runtime::Object, traits::PNSObject};
use rust_macios_objective_c_runtime_proc_macros::{
    class_init as selector_init, interface_impl, objc_sel as selector_impl, register_class,
};

pub struct Proxy {
    ptr: id,
    value: u8,
}

#[register_class(NSObject)]
impl Proxy {
    #[selector_init]
    fn new() -> Self {
        Self {
            ptr: std::ptr::null_mut(),
            value: 0,
        }
    }

    #[selector_impl("valueWithOffset:")]
    fn value_with_offset(&self, offset: u8) -> u8 {
        self.value.saturating_add(offset)
    }
}

#[interface_impl(NSObject)]
impl Proxy {
    #[method]
    fn sample(&self) -> u8 {
        5
    }
}
