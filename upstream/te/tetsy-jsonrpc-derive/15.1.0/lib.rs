pub mod server {
    use tetsy_jsonrpc_core::Result;
    use tetsy_jsonrpc_derive::rpc;

    #[rpc(server)]
    pub trait Ledger {
        #[rpc(name = "getTotal")]
        fn total(&self, account: u64) -> Result<String>;
    }
}

pub mod client {
    use tetsy_jsonrpc_core::Result;
    use tetsy_jsonrpc_derive::rpc;

    #[rpc(client)]
    pub trait Ledger {
        #[rpc(name = "getTotal")]
        fn total(&self, account: u64) -> Result<String>;
    }
}
