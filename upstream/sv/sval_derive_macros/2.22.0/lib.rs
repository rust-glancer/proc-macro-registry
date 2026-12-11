use sval::Tag;
use sval_derive::extensions::r#ref::ValueRef;

const RECORD: Tag = Tag::new("record");
const VALUE: Tag = Tag::new("field_value");

#[derive(sval::Value)]
#[sval(tag = RECORD)]
pub struct Record<T> {
    #[sval(data_tag = "VALUE")]
    pub value: T,
    #[sval(skip)]
    pub cache: String,
}

#[derive(sval::Value)]
#[sval(ref)]
pub struct Message<'a> {
    #[sval(outer_ref)]
    pub text: &'a str,
}

pub fn assert_value_ref<'a>(value: Message<'a>) {
    fn accepts_ref<'value>(_: impl ValueRef<'value>) {}
    accepts_ref(value);
}
