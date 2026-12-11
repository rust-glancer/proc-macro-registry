#[derive(jetstream_wireformat::JetStreamWireFormat)]
pub struct Header {
    pub value: u32,
    #[jetstream(with(crate::LengthCodec))]
    pub length: u16,
    #[jetstream(skip)]
    pub ignored: String,
}

pub fn invalid(name: &str) -> jetstream_error::Error {
    jetstream_macros::err!(code: "input", severity: Warning, message: "invalid {}", name)
}

struct LengthCodec;

impl LengthCodec {
    fn byte_size(value: &u16) -> u32 {
        jetstream_wireformat::WireFormat::byte_size(value)
    }

    fn encode<W: std::io::Write>(value: &u16, writer: &mut W) -> std::io::Result<()> {
        jetstream_wireformat::WireFormat::encode(value, writer)
    }

    fn decode<R: std::io::Read>(reader: &mut R) -> std::io::Result<u16> {
        jetstream_wireformat::WireFormat::decode(reader)
    }
}
