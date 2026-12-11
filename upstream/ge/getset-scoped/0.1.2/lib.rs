use getset_scoped::{CopyGetters, Getters, MutGetters, Setters};

#[derive(Getters, CopyGetters, MutGetters, Setters)]
pub struct Record {
    #[getset(get = "pub")]
    name: String,
    #[getset(get_copy = "pub", get_mut = "pub", set = "pub")]
    count: u32,
}
