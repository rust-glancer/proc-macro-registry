pub struct Counter {
    pub count: usize,
}

#[swc_trace_macro::swc_trace]
impl Counter {
    pub fn count(&self) -> usize {
        self.count
    }
}
