pub struct Wire {
    pub id: u8,
}

#[derive(one_dto_mapper::From)]
#[from(Wire)]
pub struct Input {
    pub id: u8,
}

#[derive(one_dto_mapper::Into)]
#[into(Wire)]
pub struct Output {
    pub id: u8,
}

pub type MapError = std::convert::Infallible;

#[derive(one_dto_mapper::TryFrom)]
#[try_from(T = "Wire", Error = "MapError")]
pub struct Checked {
    pub id: u8,
}

#[derive(one_dto_mapper::TryInto)]
#[try_into(Error = crate::MapError, T = crate::Wire)]
pub struct CheckedOutput {
    pub id: u8,
}
