use near_async::{
    MultiSend, MultiSenderFrom,
    messaging::{AsyncSender, CanSend, CanSendAsync, MultiSenderFrom as _, Sender},
};

#[derive(MultiSend, MultiSenderFrom)]
pub struct Senders {
    pub log: Sender<String>,
    pub validate: AsyncSender<u32, bool>,
}

#[derive(MultiSend, MultiSenderFrom)]
pub struct Tuple(pub Sender<String>, pub AsyncSender<u32, bool>);

pub fn deliver(senders: &Senders, text: String) {
    senders.send(text);
}

pub fn convert<A>(input: std::sync::Arc<A>) -> Senders
where
    A: CanSend<String> + CanSendAsync<u32, bool>,
{
    Senders::multi_sender_from(input)
}
