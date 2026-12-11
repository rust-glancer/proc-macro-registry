use asn1_codecs_derive::{AperCodec, UperCodec};

#[derive(Debug, AperCodec, UperCodec)]
#[asn(type = "INTEGER", lb = "0", ub = "255")]
pub struct ProcedureCode(pub u8);

#[derive(Debug, AperCodec, UperCodec)]
#[asn(type = "BOOLEAN")]
pub struct Flag(pub bool);

#[derive(Debug, AperCodec, UperCodec)]
#[asn(type = "NULL")]
pub struct Missing;

pub fn encode(
    code: &ProcedureCode,
    data: &mut asn1_codecs::PerCodecData,
) -> Result<(), asn1_codecs::PerCodecError> {
    asn1_codecs::aper::AperCodec::aper_encode(code, data)
}
