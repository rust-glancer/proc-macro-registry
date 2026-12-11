use async_trait::async_trait;
use automato::statemachine;
use std::marker::PhantomData;

statemachine! {
    Job: u32 {
        init Queued: String { start => Running },
        Running {},
    }
}

pub fn state(job: &WrappedJob<(), Log>) -> Option<&str> {
    match job {
        WrappedJob::Queued(job) => Some(job.state.data()),
        WrappedJob::Running(_) => None,
    }
}

pub struct Log;

#[async_trait]
impl Observer<()> for Log {
    type ID = u32;
    type Error = ();
}
