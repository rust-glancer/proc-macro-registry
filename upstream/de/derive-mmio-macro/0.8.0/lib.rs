use derive_mmio::Mmio;

#[derive(Mmio)]
#[repr(C)]
pub struct Timer {
    #[mmio(Read, Write, Modify)]
    count: u32,
    #[mmio(PureRead)]
    status: u32,
    _reserved: u32,
}

#[derive(Mmio)]
#[mmio(no_owned, const_ptr)]
#[repr(C)]
pub struct Counters {
    #[mmio(PureRead)]
    counts: [u16; 8],
}

pub fn register_status(timer: &MmioTimer<'_>) -> u32 {
    timer.read_status()
}

pub fn counter_count(counters: &MmioCounters<'_>) -> usize {
    counters.len_counts()
}
