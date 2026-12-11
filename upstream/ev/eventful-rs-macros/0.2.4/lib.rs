use eventful_rs::{declare_shard, eventful, events};

declare_shard!(pub Worker, runtime = std);

#[events]
pub trait Updates {
    fn changed(&self, value: usize);
}

#[eventful(Updates, shard = Worker)]
pub struct Counter;
