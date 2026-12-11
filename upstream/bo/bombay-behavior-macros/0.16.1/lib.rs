use behavior::{Actions, BehaviorActed, MailAddr, behavior};
use behavior_actors::pool::{Assignment, pool_worker};
use bombay_behavior_macros::SendProduct;

pub struct Counter(u32);

#[behavior(addr = MailAddr, message = u8)]
impl Counter {
    fn receive(&mut self, _: MailAddr, value: u8) -> BehaviorActed<Self> {
        self.0 += u32::from(value);
        Ok(Actions::cont())
    }
}

pub struct Worker;

#[pool_worker(addr = MailAddr, result = u16)]
impl Worker {
    fn transition(&mut self, assignment: Assignment<u8>) -> WorkerActed<Self> {
        let result = u16::from(*assignment.payload());
        Ok(Actions::cont().with_send(assignment.complete(result)))
    }
}

#[derive(SendProduct)]
pub struct Product<A, B> {
    pub log: A,
    pub jobs: B,
}
