use derive_io::{
    AsFileDescriptor, AsSocketDescriptor, AsyncRead, AsyncWrite, BufRead, Read, Write,
};

#[derive(Read, BufRead)]
pub struct Reader<T: std::io::BufRead> {
    #[read]
    inner: T,
}

#[derive(Write)]
pub struct Writer<T: std::io::Write>(#[write] pub T);

#[derive(AsyncRead, AsyncWrite)]
pub struct Duplex<T: tokio::io::AsyncRead + tokio::io::AsyncWrite> {
    #[read]
    #[write]
    inner: T,
}

#[derive(AsFileDescriptor)]
pub struct File(#[descriptor] pub std::fs::File);

#[derive(AsSocketDescriptor)]
pub struct Socket(#[descriptor] pub std::net::TcpStream);
