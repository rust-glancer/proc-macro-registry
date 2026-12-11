use ext_index_macro::TantivySearchIndex;
use tantivy_ext::{Str, Tokenized};

#[derive(Clone, Debug, TantivySearchIndex)]
pub struct Document {
    #[tantivy_ext("primary_key")]
    pub key: Str,
    pub title: Tokenized,
}
