use std::future::Future;

pub struct Storage;

pub trait Transaction {
    fn read(&self, key: u32) -> impl Future<Output = Option<u32>> + Send;
}

#[nan_serve_dal_tx_impl::impl_transaction(Storage, Transaction, read)]
async fn implementation(&self, key: u32) -> Option<u32> {
    Some(key)
}
