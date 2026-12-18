use big_bad_bool::bitpack;

#[bitpack(storage = u16, version = 4)]
pub struct Register {
    #[bits(3)]
    #[flags(active = 1, queued = 2)]
    #[labels(off = 0)]
    state: u8,
    #[bits(5)]
    count: u16,
}

pub fn pending(count: u16) -> bool {
    Register::new(0, count)
        .with_state_queued()
        .has_state_queued()
}

pub const STATE_FLAGS: &[big_bad_bool::BitFlag] = Register::FLAGS;
pub const STATE_LABELS: &[big_bad_bool::ValueLabel] = Register::LABELS;
