#[derive(tw2_jsonrpc::__serde::Serialize, tw2_jsonrpc_macros::Params)]
#[serde(crate = "tw2_jsonrpc::__serde")]
pub struct Request<T>
where
    T: Clone,
{
    pub value: T,
}

pub struct Echo;

#[tw2_jsonrpc_macros::rpc_service]
impl Echo {
    #[rpc_method]
    pub async fn echo(&self, value: String) -> tw2_jsonrpc::errors::Result<String> {
        Ok(value)
    }
}
