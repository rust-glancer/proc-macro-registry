use blue_lang_host::{host, Host, HostFn};

#[derive(Default)]
pub struct Counter {
    value: i64,
}

#[host(prefix = "counter_")]
impl Counter {
    pub fn add(&mut self, value: i64) -> i64 {
        self.value += value;
        self.value
    }

    #[blue(name = "current")]
    pub fn value(&self) -> i64 {
        self.value
    }
}

pub fn surface() -> &'static [HostFn] {
    Counter::SURFACE
}
