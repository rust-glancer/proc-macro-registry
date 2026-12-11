use dagx::{task, Task};

pub struct Step {
    sum: u64,
}

#[task]
impl Step {
    fn run(&mut self, input: &u64) -> u64 {
        self.sum + input
    }
}

pub struct Start;

#[task]
impl Start {
    async fn run() -> u64 {
        1
    }
}
