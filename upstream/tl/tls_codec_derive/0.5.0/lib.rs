use tls_codec::{
    conditionally_deserializable as ConditionalRead, TlsDeserialize as ReadWire,
    TlsDeserializeBytes as ReadBytes, TlsSerialize as WriteWire, TlsSerializeBytes as WriteBytes,
    TlsSize as WireSize,
};

#[derive(Debug, PartialEq, WireSize, ReadWire, ReadBytes, WriteWire, WriteBytes)]
pub struct Header {
    pub id: u16,
    #[tls_codec(skip)]
    pub scratch: u8,
}

#[ConditionalRead]
#[derive(Debug, PartialEq, WireSize, WriteWire)]
pub struct Inner {
    pub id: u8,
}

#[ConditionalRead]
#[derive(Debug, PartialEq, WireSize, WriteWire)]
pub struct Envelope {
    #[tls_codec(cd_field)]
    pub inner: Inner,
}

#[test]
fn public_aliases_expose_the_generated_types_and_traits() {
    use tls_codec::{Deserialize, DeserializeBytes, Serialize, SerializeBytes, Size};

    let header = Header { id: 9, scratch: 5 };
    let encoded = header.tls_serialize_bytes().unwrap();
    assert_eq!(header.tls_serialized_len(), 2);
    assert_eq!(header.tls_serialize_detached().unwrap(), encoded);
    let expected = Header { id: 9, scratch: 0 };
    assert_eq!(
        Header::tls_deserialize(&mut encoded.as_slice()).unwrap(),
        expected
    );
    assert_eq!(
        Header::tls_deserialize_bytes(&encoded).unwrap(),
        (expected, &[][..])
    );

    let send = UndeserializableEnvelope {
        inner: UndeserializableInner { id: 3 },
    };
    let encoded = send.tls_serialize_detached().unwrap();
    let read = DeserializableEnvelope::tls_deserialize(&mut encoded.as_slice()).unwrap();
    assert_eq!(read.inner.id, 3);
}
