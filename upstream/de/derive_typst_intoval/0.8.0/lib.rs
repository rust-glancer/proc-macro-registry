use derive_typst_intoval::{IntoDict, IntoValue};
use typst::foundations::IntoValue;

#[derive(IntoDict, IntoValue)]
#[rename("AsLowerCamelCase")]
pub struct Page {
    pub title_text: &'static str,
    #[rename("my subtitle")]
    pub subtitle: &'static str,
}

pub fn to_dict() -> typst::foundations::Dict {
    Page {
        title_text: "Title",
        subtitle: "Subtitle",
    }
    .into_dict()
}
