#[dynosaur::dynosaur(pub DynRead = dyn(box) Read)]
pub trait Read {
    async fn read(&self, key: u8) -> u32;
}

struct Counter(u32);

impl Read for Counter {
    async fn read(&self, key: u8) -> u32 {
        self.0 + u32::from(key)
    }
}

pub fn dynamic() -> Box<DynRead<'static>> {
    DynRead::new_box(Counter(2))
}

#[dynosaur::dynosaur(DynLocal = dyn(box) Local, bridge(none))]
trait Local {
    async fn run(&self);
}
