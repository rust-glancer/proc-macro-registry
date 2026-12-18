use kardia_macros::Service;

#[derive(Service)]
#[service(name = "database")]
pub struct Db<T: Send + Sync + 'static>(pub T);

#[derive(Service)]
#[service(crate = ::kardia_core, name = "cache")]
pub struct Cache;
