use restate_sdk::prelude::*;

pub struct Greeter;

#[restate_sdk::service]
impl Greeter {
    #[handler(
        name = "SayHello",
        inactivity_timeout = "30s",
        ingress_private = true,
        invocation_retry_policy(
            max_attempts = 5,
            initial_interval = "1s",
            factor = 2.0,
            on_max_attempts = "pause"
        )
    )]
    async fn hello(&self, _: Context<'_>, name: String) -> HandlerResult<String> {
        Ok(format!("Hello, {name}"))
    }
}
