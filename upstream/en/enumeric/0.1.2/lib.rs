use enumeric::range_enum;

#[range_enum]
pub enum Code {
    #[range(0..3)]
    Item,
    Other,
}

#[range_enum]
pub enum Extended {
    #[range(20..=22)]
    Item { id: u16 },
}

pub fn variants() -> (Code, Extended) {
    (Code::Item2, Extended::Item22 { id: 4 })
}
