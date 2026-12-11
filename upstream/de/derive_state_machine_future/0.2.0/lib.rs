extern crate futures;
#[macro_use]
extern crate state_machine_future;

use futures::Poll;
use state_machine_future::RentToOwn;

#[derive(StateMachineFuture)]
pub enum Job {
    #[state_machine_future(start)]
    #[state_machine_future(transitions(Ready))]
    Begin,
    #[state_machine_future(ready)]
    #[state_machine_future(error)]
    Ready(u32),
}

impl PollJob for Job {
    fn poll_begin<'a>(_: &'a mut RentToOwn<'a, Begin>) -> Poll<AfterBegin, u32> {
        Ok(futures::Async::Ready(Ready(7).into()))
    }
}

pub fn start() -> JobFuture {
    Job::start()
}
