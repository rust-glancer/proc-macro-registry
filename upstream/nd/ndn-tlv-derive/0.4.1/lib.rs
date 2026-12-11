use ndn_tlv::{bytes::Bytes, Tlv};

#[derive(Tlv)]
#[tlv(8)]
pub struct GenericNameComponent {
    pub name: Bytes,
}

#[derive(Tlv)]
#[tlv(1)]
pub struct ImplicitSha256DigestComponent(Bytes);

#[derive(Tlv)]
pub enum NameComponent {
    GenericNameComponent(GenericNameComponent),
    ImplicitSha256DigestComponent(ImplicitSha256DigestComponent),
}

#[derive(Tlv)]
pub struct Payload(Bytes);

#[derive(Tlv)]
#[tlv(10)]
pub struct Tagged<T>(pub T);

pub fn tagged(value: GenericNameComponent) -> Bytes {
    ndn_tlv::TlvEncode::encode(&Tagged(value))
}
