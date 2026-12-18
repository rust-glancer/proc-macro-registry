use laterite_core::i18n::Text;
use laterite_core::{t, tn, tp, Model};

#[derive(Model)]
#[model(table = "posts")]
pub struct Post {
    #[model(column = "heading")]
    pub title: String,
    #[model(column = "post_id")]
    pub id: i64,
}

pub fn hello(name: String) -> Text {
    t!("Hello {name}", name = name)
}

pub fn open_verb() -> Text {
    tp!("verb", "Open")
}

pub fn count_items(count: usize) -> Text {
    tn!("{n} item", "{n} items", n = count)
}
