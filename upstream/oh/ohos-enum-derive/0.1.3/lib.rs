#![allow(dead_code)]

use ohos_enum_derive::EnumFrom;

type Raw = i32;
const STATE_STARTED: Raw = 1;
const KNOWN_STOPPED: Raw = 2;

#[derive(EnumFrom)]
#[config(Raw, "STATE_", u32)]
enum State {
    Started,
    #[alias("KNOWN_STOPPED")]
    Stopped,
    #[fallback]
    Other(Raw),
}

fn check() {
    let _: State = 99u32.into();
    let _: Raw = State::Started.into();
    let _: Option<State> = State::try_from_raw(KNOWN_STOPPED);
}
