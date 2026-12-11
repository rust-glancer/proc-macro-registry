use mogh_resolver::Resolve;

pub struct Context(pub u16);

pub trait RequestMarker {}

#[derive(Resolve)]
#[response(u16)]
#[empty_traits(RequestMarker)]
pub struct Increment(pub u16);

impl Resolve<Context> for Increment {
    async fn resolve(self, args: &Context) -> Result<Self::Response, Self::Error> {
        Ok(self.0 + args.0)
    }
}

#[derive(Resolve)]
#[response(u16)]
#[error(core::convert::Infallible)]
#[args(Context)]
pub enum Request {
    Increment(Increment),
}
