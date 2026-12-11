use er::{Er, ErFormat};

#[derive(Er)]
#[er(fmt = "failure {name}")]
pub struct Failure {
    #[er(exact)]
    pub name: String,
    #[er(source)]
    pub cause: std::io::Error,
}

#[derive(Er)]
#[er(no_new)]
pub struct Manual;

#[derive(Er)]
pub struct FailureWithLocation {
    pub message: String,
    #[er(src_location)]
    pub location: &'static core::panic::Location<'static>,
}

#[derive(ErFormat)]
pub struct Payload {
    pub key: String,
    #[er(fmt_censor)]
    pub secret: String,
    #[er(fmt_skip)]
    pub hidden: String,
}

#[derive(ErFormat)]
#[er(fmt_display = "error {kind}", fmt_display_alt = Self::details)]
pub struct More {
    pub kind: String,
}

impl More {
    fn details(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "details for {}", self.kind)
    }
}

#[derive(ErFormat)]
pub enum Info {
    Plain,
    Record { name: String },
}
