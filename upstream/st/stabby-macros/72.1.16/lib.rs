use stabby::{IStable, stabby as abi_stable};

#[abi_stable(version = 2)]
#[derive(Debug, Clone, Copy)]
pub struct Timestamp {
    pub seconds: u64,
    pub nanos: u32,
}

#[stabby::stabby(no_opt)]
#[repr(transparent)]
pub struct Wrapper<T>(pub T);

pub const OPTIMAL: bool = Timestamp::has_optimal_layout();

pub fn inspect(value: Wrapper<Timestamp>) -> (u64, u32, bool) {
    let id = Timestamp::ID;
    let _report = Timestamp::REPORT;
    let compact = Wrapper::<Timestamp>::has_optimal_layout();
    (id, value.0.nanos, compact)
}

#[cfg(feature = "check-negative")]
struct Plain;

#[cfg(feature = "check-negative")]
fn no_layout() {
    let _ = Plain::has_optimal_layout(); // expected-error E0599
}
