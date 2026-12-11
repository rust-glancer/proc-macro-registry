pub async fn receive(receiver: &mut tokio::sync::mpsc::Receiver<u32>, enabled: bool) -> u32 {
    better_tokio_select::tokio_select!(
        biased,
        match .. {
            .. if let Some(value) = receiver.recv()
                && enabled =>
                value,
            _ => 0,
        }
    )
}

pub async fn receive_borrowed(enabled: bool) -> u32 {
    let future = async { 1_u32 };
    tokio::pin!(future);
    better_tokio_select::tokio_select! {
        match .. {
            .. if let value = (&mut future) && enabled => value,
            _ => 0,
        }
    }
}
