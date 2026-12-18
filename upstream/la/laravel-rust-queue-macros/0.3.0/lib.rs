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

#[derive(Queueable)]
struct Export {
    rows: u32,
}

#[laravel::queue::job(queue = "batch", tries = 3)]
impl Export {
    fn count(&self) -> u32 {
        self.rows
    }

    async fn handle(self, _attempt: &laravel::queue::Attempt) {
        let _ = self.count();
    }
}

#[derive(laravel::mail::Mailable)]
#[mail(subject = "Receipt for {number}", view = "mail.receipt")]
struct Receipt {
    #[mail(to)]
    email: String,
    number: u32,
}

#[test]
fn job_and_message_signatures() {
    use laravel::mail::Mailable;

    let _: fn(Export) -> laravel::queue::PendingDispatch<Export> = Export::dispatch;
    let _: fn(&Receipt) -> laravel::Result<laravel::mail::Message> = Receipt::build;
    let total_due = 3;
    let _: laravel::slack::Markdown = laravel::slack::markdown!("Due {total}", total = total_due);
}

#[laravel::queue::middleware]
pub async fn limit(
    _attempt: &laravel::queue::Attempt,
    next: laravel::queue::Next,
    count: u32,
) -> laravel::Result<()> {
    let _ = count;
    next.run().await
}

#[test]
fn middleware_parameters() {
    let _: fn(u32) -> limit = limit;
}
