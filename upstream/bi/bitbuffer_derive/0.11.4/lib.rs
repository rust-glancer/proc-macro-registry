use bitbuffer::{BitRead, BitReadSized, BitWrite, BitWriteSized, LittleEndian};

#[derive(BitRead, BitWrite)]
pub struct Header {
    #[size = 5]
    pub mode: u8,
}

#[derive(BitReadSized, BitWriteSized)]
#[endianness = "LittleEndian"]
pub struct Payload {
    #[size = input_size]
    pub value: u16,
}

pub fn witness() -> (Option<usize>, Option<usize>) {
    (
        <Header as BitRead<'_, LittleEndian>>::bit_size(),
        <Payload as BitReadSized<'_, LittleEndian>>::bit_size_sized(5),
    )
}
