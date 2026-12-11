#![cfg(test)]

use laravel::{event::Event, queue::Queueable, workflow::workflow};

#[derive(Queueable)]
struct Import {
    #[serde(default = "default_count", rename = "total", alias = "count")]
    count: u32,
}

fn default_count() -> u32 {
    0
}

#[workflow(name = "import", queue = "slow")]
impl Import {
    async fn handle(self) -> laravel::Result<u32> {
        Ok(self.count)
    }
}

#[derive(Event)]
#[event(at_dispatch)]
struct UserAdded;

#[test]
fn workflow_and_event_expose_public_methods() {
    fn workflow_output<T: laravel::workflow::Workflow<Output = u32>>() {}
    workflow_output::<Import>();
    let _: fn(Import) -> laravel::workflow::PendingStart<Import> = Import::start;
    let _: fn(UserAdded) -> laravel::Result<()> = UserAdded::dispatch_background;
}
