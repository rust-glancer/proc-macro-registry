#[derive(quork::New, quork::FromTuple)]
pub struct Range {
    pub start: u32,
    pub end: u32,
}

#[derive(quork::ConstStr, quork::ListVariants)]
pub enum Choice {
    First,
    Second,
}

#[derive(quork::Strip)]
#[stripped(ident = Label)]
pub enum Payload {
    Number(u32),
    #[stripped(ignore)]
    Hidden(bool),
}

#[quork::time(ms)]
pub fn strings() -> (&'static str, &'static str, &'static str) {
    (
        quork::trim_lines!(" line "),
        quork::ltrim_lines!(" line "),
        quork::rtrim_lines!(" line "),
    )
}
