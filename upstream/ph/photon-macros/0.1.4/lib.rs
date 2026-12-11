use photon::{subscribe, topic, Actor, Result};

#[topic(name = "user.notifications", keyed_by = "user_id")]
pub struct Notification {
    pub user_id: String,
}

#[subscribe(topic = "user.notifications", durable = "push-worker")]
async fn on_notification(_actor: Box<dyn Actor>, _event: Notification) -> Result<()> {
    Ok(())
}
