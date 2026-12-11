pub struct Gauge(pub u32);

trait Reading {
    type Reading;
    const MAX: u32;
    fn current(&self, offset: u32) -> u32;
}

#[hidden_trait::expose]
impl Reading for Gauge {
    type Reading = u32;
    const MAX: u32 = 100;

    fn current(&self, offset: u32) -> u32 {
        self.0 + offset
    }
}

pub fn measured(gauge: &Gauge) -> u32 {
    gauge.current(1).min(Gauge::MAX)
}
