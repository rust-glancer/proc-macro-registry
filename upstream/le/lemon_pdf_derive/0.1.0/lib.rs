use lemon_pdf::object::IndirectReference;
use lemon_pdf_derive::{IndirectObject, PdfDictionary, PdfFormat};

#[derive(Debug, PdfFormat)]
#[array]
#[rename("Value")]
pub struct Entry(u32);

#[derive(PdfDictionary)]
#[omit_type(true)]
pub struct Options {
    #[rename("Count")]
    count: Option<u32>,
}

#[derive(Debug, IndirectObject)]
#[indirect_variants]
pub enum Object {
    Entry(Entry),
    Direct(u32),
}

pub fn widen(reference: IndirectReference<Entry>) -> IndirectReference<Object> {
    reference.into()
}
