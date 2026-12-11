use thisenum::Const;

#[derive(Const, Debug)]
#[armtype(u16)]
pub enum Code {
    #[value = 2]
    Quit,
    #[value = 3]
    Pause,
}

#[derive(Const, Debug)]
#[armtype(&[u8])]
pub enum Tag {
    #[value = b"ok"]
    Complete,
}

#[derive(thisenum::ConstEach, Debug)]
pub enum Mixed {
    #[value = "name"]
    Label,
    #[armtype(u16)]
    #[value = 3]
    Pause,
    Unset,
}

pub fn pause_code() -> Option<&'static u16> {
    Mixed::Pause.value()
}
