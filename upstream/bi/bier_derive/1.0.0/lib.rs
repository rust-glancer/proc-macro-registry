use bier_derive::{Deserialize, Serialize};
use std::io;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub trait Serialize {
    async fn serialize<W: AsyncWrite + Unpin + Send>(&self, writer: W) -> io::Result<usize>;
}

pub trait Deserialize: Sized {
    async fn deserialize<R: AsyncRead + Unpin + Send>(reader: R) -> io::Result<Self>;
}

impl Serialize for u8 {
    async fn serialize<W: AsyncWrite + Unpin + Send>(&self, mut writer: W) -> io::Result<usize> {
        writer.write_u8(*self).await?;
        Ok(1)
    }
}

impl Deserialize for u8 {
    async fn deserialize<R: AsyncRead + Unpin + Send>(mut reader: R) -> io::Result<Self> {
        reader.read_u8().await
    }
}

#[derive(Serialize, Deserialize)]
pub struct Record<T: Serialize + Deserialize> {
    pub tag: u8,
    pub payload: T,
}
