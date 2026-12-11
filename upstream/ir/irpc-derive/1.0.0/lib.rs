use irpc::{Channels, Service, channel::oneshot, rpc_requests};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct RunJob(pub u64);

#[derive(Debug, Serialize, Deserialize)]
pub struct StopJob;

#[rpc_requests(message = JobMessage, no_rpc, span_propagation)]
#[derive(Debug, Serialize, Deserialize)]
pub enum JobService {
    #[rpc(tx = oneshot::Sender<u64>)]
    Run(RunJob),
    #[rpc()]
    Stop(StopJob),
}

pub type JobResponseChannel = <RunJob as Channels<JobService>>::Tx;
pub type Message = <JobService as Service>::Message;
pub const CARRIES_SPAN: bool = <JobService as Service>::SPAN_PROPAGATION;
