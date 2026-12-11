use data_doc::GetDataDocs;

#[derive(data_doc_derive::GetDataDocs)]
pub struct Record {
    /// Documented field.
    pub count: u8,
}

#[derive(data_doc_derive::GetDataDocs)]
pub enum Selection {
    /// An active selection.
    Active {
        /// A display label.
        label: String,
    },
    Inactive,
}

pub fn docs() -> Vec<data_doc::DataDoc> {
    Record::get_data_docs()
}
