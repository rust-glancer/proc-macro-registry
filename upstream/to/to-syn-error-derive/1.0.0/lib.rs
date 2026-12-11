use std::fmt;
use to_syn_error::ToSynError;

#[derive(ToSynError)]
pub enum InputError {
    Missing,
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("missing")
    }
}
