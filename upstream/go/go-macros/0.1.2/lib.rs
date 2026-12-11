use go_macros::{make_chan, runtime, select};
use gorust::Channel;

#[runtime]
pub fn run(value: usize) -> usize {
    value + 1
}

pub fn channels(size: usize) -> (Channel<u8>, Channel<u8>) {
    (make_chan!(u8), make_chan!(u8, size + 1))
}

pub fn receive(channel: &Channel<u8>, mut accept: impl FnMut(u8)) {
    select!(
        value <- channel => { accept(value); },
        default => {}
    );
}

pub fn send(channel: &Channel<u8>, value: u8) {
    select!(
        channel.send(value) => {},
        default => {}
    );
}
