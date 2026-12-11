#[orx_meta::queue(Queue; Empty, One, More)]
pub trait Task {
    fn run(&self, count: usize);
}

impl Task for u32 {
    fn run(&self, _count: usize) {}
}

pub fn queue() -> One<u32> {
    Empty::new().push(1u32)
}
