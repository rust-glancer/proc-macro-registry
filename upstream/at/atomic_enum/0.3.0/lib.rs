#![no_std]
#![allow(dead_code)]

use atomic_enum::atomic_enum;
use core::sync::atomic::Ordering;

#[atomic_enum]
#[derive(PartialEq)]
pub enum State {
    Off = 4,
    On,
}

#[atomic_enum(SharedPhase)]
pub(crate) enum Phase {
    Start,
}

fn check() {
    let state = AtomicState::new(State::Off);
    let _: State = state.load(Ordering::Relaxed);
    let _: Result<State, State> =
        state.compare_exchange(State::Off, State::On, Ordering::AcqRel, Ordering::Relaxed);
    let _: Phase = SharedPhase::from(Phase::Start).into_inner();
}
