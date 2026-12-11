use ouroboros::self_referencing as with_borrow;

#[with_borrow(pub_extras)]
pub struct Record {
    text: String,
    #[borrows(text)]
    pub view: &'this str,
}

pub fn build(text: String) -> Record {
    RecordBuilder {
        text,
        view_builder: |text| &text[..],
    }
    .build()
}

pub fn read(record: &Record) -> &str {
    record.borrow_view()
}

#[ouroboros::self_referencing]
pub struct ClosureOnly {
    text: String,
    #[borrows(text)]
    #[not_covariant]
    pub view: &'this str,
}

pub fn len(record: &ClosureOnly) -> usize {
    record.with_view(|view| view.len())
}
