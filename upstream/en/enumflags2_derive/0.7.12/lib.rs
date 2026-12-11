#![allow(dead_code)]

use enumflags2::{BitFlags, bitflags as flags};

#[flags(default = Read | Write)]
#[repr(u8)]
#[derive(Clone, Copy)]
enum Access {
    Read = 1,
    Write = 2,
    Execute,
}

fn check() {
    let _: BitFlags<Access> = Access::Read | Access::Write;
    let _: BitFlags<Access> = !Access::Execute;
    let _: u8 = BitFlags::<Access>::default().bits();
}

#[flags]
#[repr(u8)]
#[derive(Clone, Copy)]
enum Channel {
    Main,
    Alternate,
    Debug,
}

const _: () = {
    assert!(Channel::Main as u8 == 1);
    assert!(Channel::Alternate as u8 == 2);
    assert!(Channel::Debug as u8 == 4);
};
