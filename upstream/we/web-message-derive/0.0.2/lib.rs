#[derive(web_message::Message)]
pub struct Status {
    pub ready: bool,
    pub message: String,
}

#[derive(web_message::Message)]
pub enum Control {
    Start,
    Stop,
}
