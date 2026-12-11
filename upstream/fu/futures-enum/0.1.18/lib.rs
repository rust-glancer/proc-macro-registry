use futures_enum::{AsyncBufRead, AsyncRead, AsyncSeek, AsyncWrite, Future, Sink, Stream};

#[derive(Future)]
pub enum EitherFuture<A, B> {
    A(A),
    B(B),
}

#[derive(Stream)]
pub enum EitherStream<A, B> {
    A(A),
    B(B),
}

#[derive(Sink)]
pub enum EitherSink<A, B> {
    A(A),
    B(B),
}

#[derive(AsyncRead, AsyncWrite, AsyncSeek, AsyncBufRead)]
pub enum EitherIo<A, B> {
    A(A),
    B(B),
}

pub fn ready() -> impl std::future::Future<Output = u32> {
    EitherFuture::<_, futures::future::Ready<u32>>::A(futures::future::ready(1))
}

pub fn buffered() -> impl futures::io::AsyncBufRead {
    EitherIo::<_, futures::io::Cursor<Vec<u8>>>::A(futures::io::Cursor::new(vec![1_u8]))
}
