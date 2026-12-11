use sunset::sshwire::{BinString, SSHDecode, SSHDecodeEnum, SSHEncode, SSHEncodeEnum};

#[derive(sunset_sshwire_derive::SSHEncode, sunset_sshwire_derive::SSHDecode)]
pub struct Record<'a> {
    pub bytes: BinString<'a>,
}

#[derive(sunset_sshwire_derive::SSHEncode, sunset_sshwire_derive::SSHDecode)]
#[sshwire(variant_prefix, decode_unknown_fail)]
pub enum Request {
    #[sshwire(variant = "ping")]
    Ping(u32),
    #[sshwire(variant = "pong")]
    Pong,
}

pub fn verify<'a>() {
    fn record<'a, T: SSHEncode + SSHDecode<'a>>() {}
    fn request<T: SSHEncodeEnum + for<'a> SSHDecodeEnum<'a>>() {}
    record::<'a, Record<'a>>();
    record::<'a, Request>();
    request::<Request>();
}
