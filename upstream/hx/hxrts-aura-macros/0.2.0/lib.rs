pub mod aura_core {
    pub mod types {
        pub mod identifiers {
            pub type ContextId = u64;
        }

        pub mod facts {
            pub struct FactTypeId(pub String);

            impl FactTypeId {
                pub fn as_str(&self) -> &str {
                    &self.0
                }
            }

            impl From<&str> for FactTypeId {
                fn from(value: &str) -> Self {
                    Self(value.into())
                }
            }

            pub enum FactEncoding {
                DagCbor,
            }

            pub struct FactEnvelope {
                pub type_id: FactTypeId,
                pub schema_version: u16,
                pub encoding: FactEncoding,
                pub payload: Vec<u8>,
            }
        }
    }

    pub mod util {
        pub mod serialization {
            pub fn to_vec<T>(_: &T) -> Result<Vec<u8>, ()> {
                Ok(Vec::new())
            }

            pub fn from_slice<T>(_: &[u8]) -> Result<T, ()> {
                Err(())
            }
        }
    }
}

pub mod aura_journal {
    use super::aura_core::types::{facts::FactEnvelope, identifiers::ContextId};

    pub trait DomainFact {
        fn type_id(&self) -> &'static str;
        fn schema_version(&self) -> u16;
        fn context_id(&self) -> ContextId;
        fn to_envelope(&self) -> FactEnvelope;
        fn from_envelope(envelope: &FactEnvelope) -> Option<Self>
        where
            Self: Sized;
    }
}

#[derive(hxrts_aura_macros::DomainFact)]
#[domain_fact(type_id = "chat", schema_version = 2)]
pub struct Message {
    pub context_id: aura_core::types::identifiers::ContextId,
    pub body: String,
}
