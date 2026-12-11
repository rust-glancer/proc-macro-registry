use sequoia_seq::{LoadedApp, SeqError};
use sequoia_seq_macros::include_seq;

pub fn load() -> Result<LoadedApp, SeqError> {
    include_seq!("Main.seq")
        .configure(|bindings| bindings)
        .load()
}
