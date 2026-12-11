use s2rs_derive::{deref, Forwarder};

#[deref(inner)]
pub struct Wrapper {
    pub inner: String,
}

pub struct Blob(pub String);

impl From<String> for Blob {
    fn from(value: String) -> Self {
        Self(value)
    }
}

#[derive(Forwarder)]
pub enum Event {
    #[forward(String)]
    Text(Blob),
    #[forward]
    Counter(u32),
    Other(bool),
}
