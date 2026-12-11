//! Protobuf macro output includes Rust message traits, a service trait, and schema metadata.

#[proto_rs::proto_message]
pub struct Header {
    #[proto(tag = 3)]
    pub value: u32,
}

#[proto_rs::proto_dump]
pub struct External {
    #[proto(tag = 1)]
    pub flag: bool,
}

#[allow(async_fn_in_trait)]
#[proto_rs::proto_rpc]
pub trait HeaderService {
    async fn get(&self, request: Header) -> Header;
}

pub struct Wrapper<T>(pub T);

proto_rs::impl_proto_ident!(Wrapper<T>);

proto_rs::inject_proto_import!("header.proto", "external.proto");

#[test]
fn native_message_can_encode() {
    use proto_rs::{ProtoDefault, ProtoEncode};

    let header = Header { value: 15 };
    assert_eq!(header.encode_to_vec(), vec![0x18, 15]);
    assert_eq!(Header::proto_default().value, 0);
}

#[cfg(all(test, feature = "build-schemas"))]
#[test]
fn generic_types_can_publish_a_schema_identity() {
    use proto_rs::schemas::ProtoIdentifiable;

    assert!(!Wrapper::<u32>::PROTO_IDENT.name.is_empty());
}
