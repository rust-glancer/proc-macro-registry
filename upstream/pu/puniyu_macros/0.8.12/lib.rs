#[puniyu_plugin::plugin(desc = "Registry witness", prefix = "example")]
pub struct SamplePlugin;

#[derive(serde::Serialize, puniyu_plugin::Config)]
pub struct PluginConfig {
    pub value: u8,
}

mod adapter {
    use puniyu_adapter as api;

    #[api::on_load]
    pub async fn load() {}

    #[api::on_unload]
    pub async fn unload() {}

    #[api::server]
    pub async fn routes() {}

    #[derive(serde::Serialize, api::Config)]
    pub struct AdapterConfig {
        pub value: u8,
    }
}

#[puniyu_plugin::task(cron = "0 0 * * *")]
async fn cleanup() -> puniyu_plugin::result::Result {
    Ok(())
}

#[puniyu_plugin::arg(name = "count", type = "int")]
#[puniyu_plugin::command(name = "sample")]
async fn sample(
    _context: &puniyu_plugin::context::MessageContext,
) -> puniyu_plugin::result::Result<puniyu_plugin::command::CommandAction> {
    unimplemented!()
}

#[puniyu_macros::config(name = "marker")]
pub struct ConfigMarker;
