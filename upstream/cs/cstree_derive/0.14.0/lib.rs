use cstree::Syntax as TreeKind;

#[derive(TreeKind, Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Kind {
    Root,
    #[static_text("+")]
    Plus,
    Word,
}

#[test]
fn syntax_kinds_keep_raw_values_and_static_text() {
    assert_eq!(Kind::from_raw(Kind::Plus.into_raw()), Kind::Plus);
    assert_eq!(Kind::Plus.static_text(), Some("+"));
    assert_eq!(Kind::Word.static_text(), None);
}
