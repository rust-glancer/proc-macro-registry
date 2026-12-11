use gotham::handler::HandlerFuture;
use gotham::middleware::{Middleware, NewMiddleware};
use gotham::router::response::StaticResponseExtender;
use gotham::state::{State, StateData};
use std::pin::Pin;

#[derive(StateData)]
pub struct RequestData(pub u32);

#[derive(StaticResponseExtender)]
pub struct Rejected;

#[derive(Clone, NewMiddleware)]
pub struct PassThrough;

impl Middleware for PassThrough {
    fn call<Chain>(self, state: State, chain: Chain) -> Pin<Box<HandlerFuture>>
    where
        Chain: FnOnce(State) -> Pin<Box<HandlerFuture>> + Send + 'static,
    {
        chain(state)
    }
}
