#[derive(j8::Trace)]
pub struct Counter {
    pub value: f64,
}

#[j8::function("answer")]
pub fn answer() -> f64 {
    42.0
}

#[derive(j8framework::Collect)]
pub struct StoredValue {
    pub value: f64,
}

#[j8::class]
impl Counter {
    fn value(&self) -> f64 {
        self.value
    }
}
