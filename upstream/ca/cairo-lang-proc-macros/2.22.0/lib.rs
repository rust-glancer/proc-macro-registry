use std::sync::Arc;

use cairo_lang_proc_macros::{DebugWithDb, HeapSize, SemanticObject, interned, tracked};

#[derive(HeapSize)]
pub struct Buffer {
    pub data: Vec<u8>,
    pub shared: Arc<String>,
}

#[derive(DebugWithDb)]
#[debug_db(dyn salsa::Database)]
pub struct View {
    pub name: String,
    #[hide_field_debug_with_db]
    pub cache: usize,
}

#[derive(SemanticObject)]
pub struct Record {
    pub name: String,
    #[dont_rewrite]
    pub cache: usize,
}

#[interned(revisions = 3)]
pub struct Name<'db> {
    #[returns(ref)]
    pub text: String,
}

fn result_size(value: &String) -> usize {
    value.capacity()
}

#[tracked(returns(clone), heap_size = result_size)]
pub fn name_text(db: &dyn salsa::Database) -> String {
    let _ = db;
    String::from("example")
}

#[cfg(test)]
mod tests {
    #[cairo_lang_test_utils::test]
    fn records_a_test() {
        assert_eq!(2 + 2, 4);
    }
}
