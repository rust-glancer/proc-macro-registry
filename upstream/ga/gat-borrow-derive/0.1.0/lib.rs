#[derive(gat_borrow::Reborrow)]
pub struct Borrowed<'a>(pub &'a str);

pub struct LocalBytes<'a>(pub &'a [u8]);

gat_borrow::derive_reborrow! {
    pub type BorrowedBytes<'a> = LocalBytes<'a>;
}
