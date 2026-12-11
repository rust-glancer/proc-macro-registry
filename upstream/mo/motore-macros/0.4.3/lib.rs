use motore::{service, Service};

pub struct Wrap<I> {
    pub inner: I,
}

#[service]
impl<Cx, Req, I> Service<Cx, Req> for Wrap<I>
where
    Req: Send + 'static,
    I: Send + Sync + Service<Cx, Req> + 'static,
    Cx: Send + 'static,
{
    async fn call(&self, cx: &mut Cx, req: Req) -> Result<I::Response, I::Error> {
        self.inner.call(cx, req).await
    }
}
