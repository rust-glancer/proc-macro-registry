pub async fn callers() {
    let _: (u8, bool) = futures::join!(async { 0u8 }, async { true });
    let _: Result<(u8, bool), ()> = futures::try_join!(async { Ok(0u8) }, async { Ok(true) });
}

pub async fn selected_value() -> usize {
    use futures::{FutureExt, future};

    let mut first = future::ready((vec![1u8], 2usize)).fuse();
    let mut second = future::ready(0usize).fuse();
    futures::select! {
        (record, count) = first => record.len() + count,
        fallback = second => fallback,
        complete => 0,
    }
}

pub fn select_with_default() -> usize {
    use futures::{FutureExt, future, select_biased as select_in_order};

    let mut next = future::ready("word").fuse();
    select_in_order! {
        word = next => { word.len() }
        complete => { 0 }
        default => { 1 }
    }
}

pub fn merged_stream() -> impl futures::Stream<Item = u8> {
    use futures::{future, stream, stream_select};

    stream_select!(stream::iter([1u8]), stream::once(future::ready(2u8)))
}
