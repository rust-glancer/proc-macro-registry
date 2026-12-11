use stack_queue::{assignment::UnboundedRange, BackgroundQueue};

pub struct EchoQueue;

#[stack_queue::local_queue(buffer_size = 64)]
impl BackgroundQueue for EchoQueue {
    type Task = u16;

    async fn batch_process<const N: usize>(_tasks: UnboundedRange<'_, Self::Task, N>) {}
}
