use iri_rs::{Iri, IriRef, Uri, UriRef, iri, iri_ref, uri, uri_ref};

pub const IRI: Iri<&'static str> = iri!("https://example.org/café");
pub const IRI_REF: IriRef<&'static str> = iri_ref!(r"../café#été");
pub const URI: Uri<&'static str> = uri!("https://example.org/caf%C3%A9");
pub const URI_REF: UriRef<&'static str> = uri_ref!("../cafe#summer");
