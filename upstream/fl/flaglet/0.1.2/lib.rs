#![no_std]

use flaglet::flags;

#[flags]
#[derive(Debug)]
pub enum Permission {
    Read = 1 << 0,
    Write = 0b010,
}

#[flags(u64)]
pub enum Wide {
    First = 1,
    Last = 1 << 32,
}

pub fn query() -> (u8, u64, bool, [Permission; 2]) {
    let mut selected = Permission::Read | Permission::Write;
    selected ^= Permission::Write;
    (
        selected.bits(),
        Wide::all().bits(),
        selected == Permission::Read,
        PermissionFlags::variants(),
    )
}
