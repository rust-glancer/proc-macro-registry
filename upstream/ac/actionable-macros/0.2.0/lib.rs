use actionable::{Action, Actionable, Dispatcher, PermissionDenied, Permissions};

#[derive(Action)]
pub enum Operation {
    Read,
}

#[derive(Actionable)]
pub enum Command {
    #[actionable(protection = "none")]
    Info,
}

#[derive(Dispatcher)]
#[dispatcher(input = Command)]
pub struct Handler;

#[actionable::async_trait]
impl CommandDispatcher for Handler {
    type Output = ();
    type Error = PermissionDenied;
}

#[actionable::async_trait]
impl InfoHandler for Handler {
    async fn handle(&self, _permissions: &Permissions) -> Result<(), PermissionDenied> {
        Ok(())
    }
}
