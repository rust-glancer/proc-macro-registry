use rea_rs_low::PluginContext;
use rea_rs_macros::reaper_extension_plugin;

#[reaper_extension_plugin]
fn load(_: PluginContext) -> Result<(), anyhow::Error> {
    Ok(())
}
