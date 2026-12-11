use core::marker::PhantomData;
use frame_support::{
    CloneNoBound, DebugNoBound, DefaultNoBound, EqNoBound, OrdNoBound, PalletError,
    PartialEqNoBound, PartialOrdNoBound,
};

#[derive(
    CloneNoBound,
    DebugNoBound,
    DefaultNoBound,
    EqNoBound,
    OrdNoBound,
    PartialEqNoBound,
    PartialOrdNoBound,
)]
pub struct Packet<T>(PhantomData<T>);

#[derive(PalletError)]
pub enum Fault {
    Aborted,
}

pub fn check() {
    let packet = Packet::<core::cell::Cell<u8>>::default();
    assert_eq!(packet.cmp(&packet.clone()), core::cmp::Ordering::Equal);
    assert_eq!(
        <Fault as frame_support::traits::PalletError>::MAX_ENCODED_SIZE,
        1
    );
}

#[frame_support::require_transactional]
fn inside_transaction() -> frame_support::dispatch::DispatchResult {
    Ok(())
}

#[frame_support::transactional]
pub fn save() -> frame_support::dispatch::DispatchResult {
    inside_transaction()
}
