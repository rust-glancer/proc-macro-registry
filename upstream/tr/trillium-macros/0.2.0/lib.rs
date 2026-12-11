use trillium_macros::{AsyncRead, AsyncWrite, Handler, Transport};
use trillium_server_common::{AsyncRead, AsyncWrite, Transport};

#[derive(Handler)]
pub struct Prefix {
    #[handler(except = name)]
    pub inner: &'static str,
    pub label: &'static str,
}

impl Prefix {
    fn name(&self) -> std::borrow::Cow<'static, str> {
        self.label.into()
    }
}

#[derive(AsyncRead, AsyncWrite, Transport)]
pub struct Wrapped<T>(pub T);
