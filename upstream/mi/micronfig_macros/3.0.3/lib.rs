pub struct Port(pub u16);

impl From<u16> for Port {
    fn from(value: u16) -> Self {
        Self(value)
    }
}

micronfig::config! {
    pub USER_NAME,
    pub TIMEOUT?: String > u16,
    pub PORT: String > u16 -> Port,
}

pub fn configuration() -> (&'static str, Option<u16>, &'static Port) {
    (USER_NAME(), *TIMEOUT(), PORT())
}
