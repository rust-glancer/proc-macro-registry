use shvproto::{FromRpcValue, RpcTypeStr, RpcValue, ToRpcValue};

#[derive(FromRpcValue, ToRpcValue, RpcTypeStr)]
pub struct Notice {
    pub message: String,
}

pub fn encode(text: String) -> RpcValue {
    Notice { message: text }.into()
}
