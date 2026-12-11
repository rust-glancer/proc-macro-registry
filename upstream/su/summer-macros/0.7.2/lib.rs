use summer::{auto_config, component, config::Configurable, plugin::service::Service, App};
use summer_web::WebConfigurator;

#[derive(Configurable)]
#[config_prefix = "demo"]
pub struct Settings;

#[derive(Clone)]
pub struct Client;

#[component]
pub fn client() -> Client {
    Client
}

#[derive(Clone, Service)]
pub struct Application {
    #[inject(component)]
    pub client: Client,
}

#[auto_config(WebConfigurator)]
pub async fn configure() {
    App::new();
}
