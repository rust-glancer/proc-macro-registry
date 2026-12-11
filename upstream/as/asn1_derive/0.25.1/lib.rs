pub const OBJECT: asn1::ObjectIdentifier = asn1::oid!(1, 2, 840, 113549);

#[derive(asn1::Asn1Read, asn1::Asn1Write)]
pub struct Pair {
    pub first: u16,
    pub second: bool,
}

#[derive(asn1::Asn1DefinedByRead, asn1::Asn1DefinedByWrite)]
pub enum Content<'a> {
    #[defined_by(OBJECT)]
    Text(asn1::Utf8String<'a>),
}
