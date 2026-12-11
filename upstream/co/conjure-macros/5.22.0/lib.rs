use conjure_http::{conjure_client, conjure_endpoints};
use conjure_object::log_safety::derive::LogSafe;

#[derive(LogSafe)]
pub struct Event {
    pub index: i32,
}

#[derive(conjure_object::private::DeriveWith)]
#[derive_with(PartialEq, Eq, Hash)]
pub struct UserId(i32);

#[conjure_client]
pub trait Users {
    #[endpoint(method = GET, path = "/version")]
    fn version(&self) -> Result<(), conjure_error::Error>;
}

#[conjure_endpoints]
pub trait UsersResource {
    #[endpoint(method = GET, path = "/version")]
    fn version(&self) -> Result<(), conjure_error::Error>;
}

#[conjure_http::endpoint(method = GET, path = "/version")]
pub fn standalone() {}

pub fn user_client<C>(
    client: C,
    runtime: &conjure_http::private::Arc<conjure_http::client::ConjureRuntime>,
) -> UsersClient<C> {
    <UsersClient<C> as conjure_http::client::Service<C>>::new(client, runtime)
}
