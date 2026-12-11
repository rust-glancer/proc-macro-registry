#![no_std]
#![allow(dead_code)]

use bitmask_enum::bitmask;

#[bitmask(u16)]
#[bitmask_config(inverted_flags, flags_iter, vec_debug)]
pub enum Flag {
    Read,
    Admin = 0x80,
    Write,
}

#[bitmask]
enum DefaultMask {
    First,
}

fn check() {
    let mut mask = Flag::Read | Flag::Write;
    mask &= Flag::InvertedAdmin;
    let _: u16 = mask.bits();
    let _: Option<&(&str, Flag)> = Flag::flags().next();
    let _: usize = DefaultMask::First.into();
}
