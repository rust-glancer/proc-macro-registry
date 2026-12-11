use ark_serialize::{CanonicalDeserialize as Read, CanonicalSerialize as Write, Valid};

#[derive(Write, Read)]
pub struct Packet<T: Write + Read> {
    pub value: T,
    pub flags: (bool, u8),
}

#[test]
fn callers_can_use_canonical_traits() {
    let packet = Packet {
        value: 4u32,
        flags: (true, 7),
    };
    let mut bytes = Vec::new();
    packet.serialize_compressed(&mut bytes).unwrap();
    let decoded = Packet::<u32>::deserialize_compressed(bytes.as_slice()).unwrap();
    decoded.check().unwrap();
    Packet::batch_check([&decoded].into_iter()).unwrap();
    assert_eq!(decoded.value, 4);
}
