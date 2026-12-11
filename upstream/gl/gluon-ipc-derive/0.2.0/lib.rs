use gluon_ipc::{Context, DataReader, Handler};

#[derive(Debug, Handler)]
pub struct Receiver;

impl Receiver {
    async fn dispatch_one_way(
        &self,
        _: u32,
        _: DataReader,
        _: Context,
    ) -> Result<(), gluon_ipc::SendError> {
        Ok(())
    }
}

pub fn needs_handler<T: Handler>(_: T) {}

pub fn check() {
    needs_handler(Receiver);
}
