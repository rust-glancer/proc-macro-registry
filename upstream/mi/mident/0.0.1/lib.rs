use mident::mident;

mident! { pub const #concat(HEAD _ COUNT): u32 = 4; }

mod config {
    pub mod names {
        pub struct Name;
    }
}

mident! { pub type Names = #ty_path(config::names::entry) Name; }

pub fn witness() -> (u32, Names) {
    (HEAD_COUNT, config::names::Name)
}
