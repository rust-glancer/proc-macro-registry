#[derive(abomonation_derive::Abomonation)]
pub struct Record {
    pub bytes: Vec<u8>,
    #[unsafe_abomonate_ignore]
    pub marker: u8,
}
