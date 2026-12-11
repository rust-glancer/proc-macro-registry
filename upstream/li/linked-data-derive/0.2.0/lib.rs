use linked_data::{DeserializeLinkedData, SerializeLinkedData};

fn default_title() -> String {
    String::from("Untitled")
}

#[derive(SerializeLinkedData, DeserializeLinkedData)]
pub struct Book {
    #[ld(prop = "https://example.org/title", default = default_title)]
    pub title: String,
}

#[derive(SerializeLinkedData, DeserializeLinkedData)]
pub enum Choice {
    #[ld(id = "https://example.org/default")]
    Default,
    Plain(String),
    Named {
        #[ld(prop = "https://example.org/title")]
        title: String,
    },
}

#[derive(SerializeLinkedData, DeserializeLinkedData)]
pub struct Label(String);

pub fn facade_traits<R: Clone + Ord>() {
    fn needs_both<T: SerializeLinkedData<R> + DeserializeLinkedData<R>, R: Clone + Ord>() {}
    needs_both::<Book, R>();
    needs_both::<Choice, R>();
    needs_both::<Label, R>();
}
