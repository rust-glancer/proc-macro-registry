use derive_debug_extras::DebugExtras;

#[derive(DebugExtras)]
pub struct Status {
    #[debug_as_display]
    pub tag: String,
    #[debug_ignore]
    pub token: String,
}

#[derive(DebugExtras)]
#[debug_single_tuple_inline]
pub struct Stamp(pub u64);

#[derive(DebugExtras)]
pub enum Event {
    Started,
    #[debug_single_tuple_inline]
    Label(String),
    Complete {
        #[debug_as_display]
        result: String,
        #[debug_ignore]
        detail: String,
    },
}
