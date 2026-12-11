use neocogi_com_sdk::{
    ComDeserialize, ComPtr, ComSerialize, INcBytesAbi, NC_E_NOT_FOUND, NcPluginDescriptor,
    NcStatus, RuntimeHandle, com_main, plugin,
};

#[derive(ComSerialize, ComDeserialize, Default)]
#[com_deserialize(default)]
pub struct Price {
    pub items: u32,
    pub total: i64,
}

#[derive(ComSerialize, ComDeserialize)]
pub struct Pair(pub u32, pub i64);

pub mod entry {
    use super::*;

    mod host {
        use super::RuntimeHandle;

        pub fn initialize_runtime() -> RuntimeHandle {
            unimplemented!()
        }
    }

    #[com_main(neocogi_com_host = host)]
    pub fn main(_runtime: RuntimeHandle) {}
}

#[plugin(name = "org.example.registry", version = "1.0.0")]
fn acquire(_runtime: RuntimeHandle) -> Result<ComPtr<INcBytesAbi>, NcStatus> {
    Err(NC_E_NOT_FOUND)
}

pub const DESCRIPTOR: &NcPluginDescriptor = plugin_descriptor();

#[neocogi_com_sdk::com_object]
pub struct Shared(pub u32);

#[neocogi_com_sdk::com_object(ownership = exclusive)]
pub struct Exclusive(pub u32);

pub fn shared(value: u32) -> ComPtr<neocogi_com_sdk::IUnknown, neocogi_com_sdk::ThreadLocal> {
    Shared::from_value(Shared(value))
}

pub fn exclusive(
    value: u32,
) -> neocogi_com_sdk::ComBox<neocogi_com_sdk::IUnknown, neocogi_com_sdk::ThreadLocal> {
    Exclusive::into_box(Exclusive(value))
}
