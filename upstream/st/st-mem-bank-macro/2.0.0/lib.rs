#[derive(st_mem_bank_macro::MultiRegister)]
#[repr(C)]
pub struct Samples {
    pub x: u16,
    pub y: u16,
}

pub fn round_trip(samples: &Samples) -> Samples {
    Samples::from_le_bytes(samples.to_le_bytes())
}

#[st_mem_bank_macro::mem_bank(Device, generics = 1)]
pub enum RegisterBank {
    #[main]
    Primary,
}

pub fn default_bank() -> impl BankState {
    MainBank
}
