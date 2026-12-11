use trouble_host::prelude::service;
use trouble_host::prelude::{characteristic, gatt_server, gatt_service, uuid};

#[gatt_service(uuid = service::BATTERY)]
pub struct Battery {
    #[characteristic(uuid = characteristic::BATTERY_LEVEL, read)]
    pub level: u8,
}

#[gatt_server(connections_max = 2)]
pub struct Server {
    pub battery: Battery,
}

pub fn battery_uuid() -> trouble_host::types::uuid::Uuid {
    uuid!(service::BATTERY)
}

pub fn convert_uuid(
    value: impl Into<trouble_host::types::uuid::Uuid>,
) -> trouble_host::types::uuid::Uuid {
    uuid!({ value })
}
