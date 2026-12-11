use std::sync::Arc;

use axum::response::{IntoResponse as _, Response};
use axum_extra::headers::HeaderMapExt as _;
use reduct_macros::{task, IntoResponse, Twin};

mod core {
    pub mod thread_pool {
        pub struct TaskHandle<T>(pub T);

        pub fn spawn<T>(_: &str, task: impl FnOnce() -> T) -> TaskHandle<T> {
            TaskHandle(task())
        }
    }
}

pub struct Worker;

impl Worker {
    #[task("read sample")]
    pub fn read(self: Arc<Self>, count: usize) -> usize {
        count
    }

    #[task("flush")]
    pub fn flush(self: Arc<Self>) {}
}

#[derive(IntoResponse)]
pub struct Payload(Vec<u32>);

pub fn respond(values: Vec<u32>) -> Response {
    Payload(values).into_response()
}

pub struct Sample(pub u32);

#[derive(Twin)]
pub struct ExternalSample(Sample);

pub fn unwrap_sample(sample: Sample) -> Sample {
    ExternalSample::from(sample).into()
}
