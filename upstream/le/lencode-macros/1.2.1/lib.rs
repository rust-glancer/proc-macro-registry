#[derive(lencode_macros::Encode, lencode_macros::Decode)]
pub struct Record {
    pub id: u32,
    pub name: String,
}

#[derive(lencode_macros::Pack)]
pub struct Point {
    pub x: u32,
    pub y: u32,
}

#[derive(lencode_macros::Pack, lencode_macros::Encode)]
pub struct Code(pub u32);
