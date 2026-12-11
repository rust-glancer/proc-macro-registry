use prost_reflect::{DescriptorPool, MessageDescriptor, ReflectMessage as Reflection};

fn pool() -> DescriptorPool {
    DescriptorPool::new()
}

#[derive(Clone, PartialEq, prost::Message, Reflection)]
#[prost_reflect(message_name = "wire.Packet", descriptor_pool = "pool()")]
pub struct Packet {}

const DESCRIPTORS: &[u8] = &[];

#[derive(Clone, PartialEq, prost::Message, Reflection)]
#[prost_reflect(message_name = "wire.Other", file_descriptor_set_bytes = "DESCRIPTORS")]
pub struct Other {}

#[test]
fn callers_can_use_the_reflection_trait() {
    fn signature<T: prost_reflect::ReflectMessage>() -> fn(&T) -> MessageDescriptor {
        T::descriptor
    }

    let _ = signature::<Packet>();
    let _ = signature::<Other>();
}
