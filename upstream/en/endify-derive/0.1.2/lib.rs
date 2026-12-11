use endify::Endify;

#[derive(Endify)]
pub struct Header {
    pub tag: u16,
    pub count: u32,
}

#[derive(Endify)]
pub struct Sample(pub u8, pub u16);
