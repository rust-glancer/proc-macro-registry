use extern_trait::extern_trait;

#[extern_trait(pub Proxy)]
pub trait Compute {
    fn new(value: u32) -> Self;
    fn get(&self) -> u32;
}

struct Counter(u32);

#[extern_trait]
impl Compute for Counter {
    fn new(value: u32) -> Self {
        Self(value)
    }

    fn get(&self) -> u32 {
        self.0
    }
}

pub fn compute(value: u32) -> u32 {
    let proxy = Proxy::new(value);
    assert_eq!(proxy.downcast_ref::<Counter>().get(), value);
    proxy.into_impl::<Counter>().get()
}
