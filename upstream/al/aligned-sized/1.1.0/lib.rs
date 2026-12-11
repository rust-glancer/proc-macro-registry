#[aligned_sized::aligned_sized(anchor)]
pub struct Account<const N: usize> {
    #[size = N]
    pub payload: Vec<u8>,
    pub counter: u32,
}

pub const SIZE: usize = Account::<12>::LEN;
