extern crate self as bevy_rpc;

use bevy_ecs_rpc_macro::{RpcEventType, RpcObjectType, RpcVariantType};

pub mod core {
    pub trait RpcObject {
        fn rpc_object_type() -> u32;
    }
    pub trait RpcVariant {
        fn rpc_variant_type() -> u32;
    }
    pub trait RpcEvent {
        fn rpc_event_type() -> u32;
        fn rpc_event_invoke(bytes: &[u8], world: &mut bevy_ecs::prelude::World);
    }
}

#[derive(RpcObjectType)]
#[rpc_object_type = 12]
pub struct Object;

#[derive(RpcVariantType)]
#[rpc_variant_type = 34]
pub enum Variant {
    Ping,
}

#[derive(bevy_ecs::prelude::Event, serde::Deserialize, RpcEventType)]
#[rpc_event_type = 56]
pub struct Event;
