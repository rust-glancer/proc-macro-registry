use neutron_std_derive::CosmwasmExt;

pub mod shim {
    pub struct Any {
        pub type_url: String,
        pub value: Vec<u8>,
    }
}

#[derive(Clone, PartialEq, prost::Message, CosmwasmExt)]
#[proto_message(type_url = "/sample.QueryRequest")]
#[proto_query(path = "/sample.Query/Get", response_type = Output)]
pub struct Request {
    #[prost(string, tag = "1")]
    pub id: String,
}

#[derive(Clone, PartialEq, prost::Message)]
pub struct Output {
    #[prost(string, tag = "1")]
    pub name: String,
}

pub fn convert(request: Request) -> cosmwasm_std::QueryRequest<cosmwasm_std::Empty> {
    request.into()
}
