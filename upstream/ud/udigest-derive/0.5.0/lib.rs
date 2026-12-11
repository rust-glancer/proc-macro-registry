use udigest::Digestable;

#[derive(Digestable)]
#[udigest(tag = b"message")]
pub struct Message {
    #[udigest(rename = "payload")]
    pub body: String,
    #[udigest(skip)]
    pub temporary: (),
}

#[derive(Digestable)]
pub struct Wrapper<T> {
    #[udigest(as_bytes)]
    pub bytes: Vec<u8>,
    pub value: T,
}

#[derive(Digestable)]
pub enum Event {
    Ready,
    Payload(String),
}
