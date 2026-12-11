use bitflags::bitflags;
use bitflags_derive::{FlagsDebug, FlagsDeserialize, FlagsDisplay, FlagsFromStr, FlagsSerialize};
use std::{fmt, str::FromStr};

bitflags! {
    #[derive(FlagsDebug, FlagsDeserialize, FlagsDisplay, FlagsFromStr, FlagsSerialize)]
    pub struct Access: u16 {
        const READ = 1;
        const WRITE = 2;
    }
}

pub fn traits(
) -> impl fmt::Debug + fmt::Display + FromStr + serde::Serialize + serde::de::DeserializeOwned {
    Access::READ | Access::WRITE
}
