use codama::{codama, codama_program, CodamaAccount, CodamaErrors, CodamaType};

codama_program!(name = "token");

#[derive(CodamaAccount)]
pub struct Account;

#[derive(CodamaErrors)]
pub enum ErrorCode {
    WrongArgument,
    WrongAccount,
}

#[derive(CodamaType)]
pub struct Settings {
    #[codama(type = number(u8))]
    pub limit: u32,
}

#[codama(export(CodamaType))]
pub struct Record {
    pub name: String,
}
