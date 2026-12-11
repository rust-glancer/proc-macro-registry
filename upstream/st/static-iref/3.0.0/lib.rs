#![allow(dead_code)]

use iref::{Iri, IriRef, Uri, UriRef};
use static_iref::{iri, iri_ref, uri, uri_ref};

const MENU: &Iri = iri!("https://example.org/café");
const CAFE: &IriRef = iri_ref!("/café#menu");
const NOTES: &Uri = uri!("https://example.org/notes");
const DRAFT: &UriRef = uri_ref!("/notes#draft");
