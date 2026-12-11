use roboplc::{controller::WorkerOptions, WorkerOpts};

#[derive(WorkerOpts)]
#[worker_opts(
    name = "sensor",
    stack_size = 8192,
    scheduling = "fifo",
    priority = 80,
    cpu = "0-3",
    blocking = true
)]
pub struct Sensor;

pub fn worker_name(sensor: &Sensor) -> &str {
    sensor.worker_name()
}
