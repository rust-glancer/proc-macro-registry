pub mod plexus {
    pub struct Provenance;
    pub struct PlexusStreamItem;

    impl PlexusStreamItem {
        pub fn data(_: String, _: Provenance, _: String, _: serde_json::Value) -> Self {
            Self
        }
    }
}

pub mod plugin_system {
    pub mod types {
        use crate::plexus::{PlexusStreamItem, Provenance};

        pub trait ActivationStreamItem {
            fn content_type() -> &'static str
            where
                Self: Sized;
            fn into_plexus_item(
                self,
                provenance: Provenance,
                plexus_hash: &str,
            ) -> PlexusStreamItem;
            fn is_terminal(&self) -> bool;
        }
    }
}

#[derive(serde::Serialize, hub_macro::StreamEvent)]
#[stream_event(content_type = "updates")]
pub enum Update {
    Pending,
    #[terminal]
    Finished(u32),
}

#[hub_macro::hub_method(name = "ping")]
pub fn check(input: u32) -> u32 {
    input
}
