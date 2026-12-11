#![allow(dead_code)]

use enumn::N;

#[derive(N)]
#[repr(u16)]
enum State {
    Off = 7,
    On,
}

#[derive(N)]
enum DefaultState {
    Missing = -1,
}

#[derive(N)]
#[repr(u8, align(4))]
enum Compound {
    Only,
}

fn check() {
    let _: fn(u16) -> Option<State> = State::n;
    let _: Option<DefaultState> = DefaultState::n(-1i16);
    let _: fn(i32) -> Option<Compound> = Compound::n::<i32>;
}
