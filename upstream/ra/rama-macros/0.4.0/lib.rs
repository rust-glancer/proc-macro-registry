use rama_core::{
    conversion::FromRef,
    extensions::{Extension, FromExtensions},
};
use rama_utils::{include_dir::Dir, macros::paste};

#[derive(Debug, Extension)]
#[extension(tags(http, dns))]
pub struct Header;

#[derive(FromRef)]
pub struct State {
    pub label: String,
    #[from_ref(skip)]
    pub other: bool,
}

#[derive(FromExtensions)]
pub struct View<'a> {
    pub header: Option<&'a Header>,
}

#[derive(FromExtensions)]
pub enum Choice<'a> {
    Header(&'a Header),
}

pub const DATA: Dir<'static> = rama_utils::include_dir::include_dir!("assets");

paste! {
    pub const [<DATA _COUNT>]: u32 = 1;
}
