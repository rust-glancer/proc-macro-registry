use elys_std_deriv::CosmwasmExt;

pub mod shim {
    pub struct Any {
        pub type_url: String,
        pub value: Vec<u8>,
    }
}

#[derive(Clone, PartialEq, prost::Message, CosmwasmExt)]
#[proto_message(type_url = "/test.Msg")]
pub struct Msg {
    #[prost(uint64, tag = "1")]
    pub id: u64,
}
