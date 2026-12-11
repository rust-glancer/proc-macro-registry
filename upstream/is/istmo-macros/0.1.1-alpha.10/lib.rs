use istmo::plugins::{ServiceContext, TaskOutcome, WorkerContext};

#[istmo::message]
pub struct Coords {
    pub x: f32,
}

#[istmo::plugin(name = "demo.echo")]
pub trait Echo {
    async fn count(&self, key: String) -> u32;
}

#[istmo::service(name = "demo.sync")]
pub trait Syncer {
    async fn on_start(&self, context: ServiceContext);
}

#[istmo::worker(name = "demo.worker")]
pub trait Refresh {
    async fn run(&self, context: WorkerContext) -> TaskOutcome;
}

#[istmo::mobile_app]
fn app() {}

istmo::runtime!(plugins: [EchoClient]);

pub fn icon() -> Option<&'static [u8]> {
    istmo::app_icon!()
}
