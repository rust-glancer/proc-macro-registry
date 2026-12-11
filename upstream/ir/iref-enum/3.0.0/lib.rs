use iref::{Iri, IriRef};
use iref_enum::IriEnum;

#[derive(IriEnum)]
pub enum Vocab {
    #[iri("https://schema.org/name")]
    Name,
    Other(Other),
}

#[derive(IriEnum)]
#[iri_prefix("schema" = "https://schema.org/")]
pub enum Other {
    #[iri("schema:Text")]
    Text,
}

pub fn parse(input: &Iri) -> Result<Vocab, ()> {
    input.try_into()
}

pub fn full_iri(value: &Vocab) -> &Iri {
    value.as_ref()
}

pub fn into_ref(value: Vocab) -> &'static IriRef {
    value.into()
}
