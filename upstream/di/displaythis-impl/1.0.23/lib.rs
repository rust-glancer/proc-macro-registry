use displaythis::Display;

#[derive(Display)]
#[display("code {code}")]
pub struct Status {
    pub code: u32,
}

#[derive(Display)]
#[display("unknown")]
pub enum State {
    Unknown,
    #[display("ok")]
    Ok,
}

#[derive(Display)]
#[display("{0}")]
pub struct Location(pub std::path::PathBuf);
