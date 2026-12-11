#[derive(Clone, PartialEq, prost::Message, tx_std_derive::CosmwasmExt)]
#[proto_message(type_url = "/example.Tally")]
pub struct Tally {
    #[prost(uint32, tag = "1")]
    pub value: u32,
}
