#[fakeable::fakeable(fake_impl = fake::FakeService, fakes_feature = false)]
pub struct Service {
    value: u32,
}

#[fakeable::fakeable(fakes_feature = false)]
impl Service {
    pub fn new(value: u32) -> Self {
        Self { value }
    }

    pub fn read(&self, add: u32) -> u32 {
        self.value + add
    }
}

#[cfg(test)]
pub mod fake {
    pub struct FakeService;

    impl FakeService {
        pub fn read(&self, add: u32) -> u32 {
            10 + add
        }
    }
}
