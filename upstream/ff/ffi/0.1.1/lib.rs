use ffi::ffi;

pub struct Gauge(i32);

#[ffi(mod_name = "gauge_api", self_ty = "*mut std::ffi::c_void", from_ptr)]
impl Gauge {
    #[ffi(arg(self), arg(rest))]
    fn add(&mut self, value: i32) -> i32 {
        self.0 += value;
        self.0
    }
}

pub fn add_one() -> i32 {
    let mut gauge = Gauge(0);
    gauge_api::add((&mut gauge as *mut Gauge).cast(), 1)
}
