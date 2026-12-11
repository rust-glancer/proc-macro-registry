use kithara_test_utils::kithara;

#[kithara::measure(label = "read")]
pub fn measured() -> usize {
    kithara::measure_block!("body", 4)
}

#[kithara_test_macros::flash]
pub fn direct_flash() -> u8 {
    4
}

#[kithara::flash(io)]
pub fn bracketed() -> u8 {
    4
}

#[kithara::no_block(cpu_budget_ms = 7)]
#[kithara::allow_block]
pub async fn watched() -> u8 {
    4
}

#[kithara::rtsan_forbid_blocking]
#[kithara::rtsan_allow_blocking]
pub fn checked() -> u8 {
    4
}

pub fn count() -> usize {
    4
}

#[kithara::fixture]
pub fn subject(count: usize) -> usize {
    count
}

#[kithara::hang_watchdog]
pub fn probe_watchdog() {
    hang_tick!();
}

#[kithara::mock(api = CounterMock)]
pub trait Counter {
    fn current(&self) -> u8;
}

#[derive(Clone, Copy, kithara::IntoProbeArg)]
pub struct Count(u8);

#[derive(kithara::Probe)]
pub struct Payload {
    pub count: Count,
    #[probe(skip)]
    pub scratch: u8,
}

#[kithara::probe(count)]
pub fn emit(count: Count) {
    kithara::probe_event!(ready, count);
}

#[kithara::test]
async fn checks() {
    assert_eq!(4, measured());
}
