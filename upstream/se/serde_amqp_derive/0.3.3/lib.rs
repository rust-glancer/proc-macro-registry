use serde_amqp::{DeserializeComposite, SerializeComposite};

#[derive(Debug, PartialEq, SerializeComposite, DeserializeComposite)]
#[amqp_contract(name = "witness:packet:list", code = "0x0:0x44", encoding = "list")]
pub struct Packet<T> {
    pub value: T,
    #[amqp_contract(default)]
    pub sequence: u32,
}

#[derive(Debug, PartialEq, SerializeComposite, DeserializeComposite)]
#[amqp_contract(name = "witness:identifier", code = "0x0:0x45", encoding = "basic")]
pub struct Identifier(pub u32);

pub fn exercise() -> Result<(), serde_amqp::Error> {
    let packet = Packet {
        value: 25_u16,
        sequence: 0,
    };
    let bytes = serde_amqp::to_vec(&packet)?;
    assert_eq!(serde_amqp::from_slice::<Packet<u16>>(&bytes)?, packet);

    let id = Identifier(12);
    let bytes = serde_amqp::to_vec(&id)?;
    assert_eq!(serde_amqp::from_slice::<Identifier>(&bytes)?, id);
    Ok(())
}
