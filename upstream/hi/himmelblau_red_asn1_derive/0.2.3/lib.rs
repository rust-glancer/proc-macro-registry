use himmelblau_red_asn1::{Asn1Object, GeneralString, Integer};
use himmelblau_red_asn1_derive::Sequence;

#[derive(Default, Sequence)]
pub struct Entry {
    pub count: Integer,
}

#[derive(Default, Sequence)]
#[seq(application_tag = 4)]
pub struct WrappedEntry {
    #[seq_field(context_tag = 2)]
    pub name: Option<GeneralString>,
}

pub fn codec(value: &WrappedEntry, plain: &[u8]) -> himmelblau_red_asn1::Result<(Vec<u8>, Entry)> {
    let (_, entry) = Entry::parse(plain)?;
    Ok((value.build(), entry))
}
