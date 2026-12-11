use gasket::framework::{WorkSchedule, Worker, WorkerError};
use gasket::metrics::Counter;
use gasket_derive::Stage;

pub type Unit = ();

#[derive(Stage)]
#[stage(name = "sample", unit = "crate::Unit", worker = "crate::SampleWorker")]
pub struct Sample {
    #[metric]
    processed: Counter,
}

pub struct SampleWorker;

#[async_trait::async_trait(?Send)]
impl Worker<Sample> for SampleWorker {
    async fn bootstrap(_: &Sample) -> Result<Self, WorkerError> {
        Ok(Self)
    }

    async fn schedule(&mut self, _: &mut Sample) -> Result<WorkSchedule<Unit>, WorkerError> {
        Ok(WorkSchedule::Done)
    }

    async fn execute(&mut self, _: &Unit, _: &mut Sample) -> Result<(), WorkerError> {
        Ok(())
    }
}
