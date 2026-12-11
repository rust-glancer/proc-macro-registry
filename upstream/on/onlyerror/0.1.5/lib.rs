use onlyerror::Error;

#[derive(Debug, Error)]
pub enum Failure {
    /// An I/O error occurred.
    Io(#[from] std::io::Error),
    #[error("a wrapped error occurred")]
    Wrapped(u8, #[source] std::fmt::Error),
}

#[derive(Debug, Error)]
#[no_display]
pub enum Manual {
    Wrapped {
        #[source]
        inner: std::fmt::Error,
        value: u8,
    },
}

impl std::fmt::Display for Manual {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("manual error")
    }
}
