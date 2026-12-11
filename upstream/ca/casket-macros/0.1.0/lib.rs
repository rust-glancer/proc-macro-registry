use casket_macros::IntoDeviceInfo;

pub mod core {
    pub mod autodetect {
        pub struct DeviceInfo {
            pub vendor: String,
            pub ip: String,
            pub fields: ::std::collections::HashMap<String, serde_json::Value>,
        }
        pub trait IntoDeviceInfo {
            const VENDOR_SLUG: &'static str;
            fn into_device_info(self) -> DeviceInfo;
        }
    }
}

#[derive(IntoDeviceInfo)]
#[vendor(slug = "demo", casket = "crate")]
pub struct Device {
    #[device_info(ip)]
    pub host: String,
    pub name: String,
    #[device_info(rename = "serialNo", optional)]
    pub serial: Option<String>,
    #[device_info(skip)]
    pub hidden: u8,
}

pub fn convert(device: Device) -> core::autodetect::DeviceInfo {
    core::autodetect::IntoDeviceInfo::into_device_info(device)
}
