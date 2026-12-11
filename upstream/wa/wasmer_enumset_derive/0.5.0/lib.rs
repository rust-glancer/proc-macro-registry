use wasmer_enumset::{EnumSet, EnumSetType};

#[derive(EnumSetType)]
pub enum Permission {
    Read,
    Write,
}

#[derive(EnumSetType)]
#[enumset(no_ops)]
pub enum Mode {
    User,
}

pub fn all() -> EnumSet<Permission> {
    Permission::Read | Permission::Write
}

pub fn modes() -> EnumSet<Mode> {
    EnumSet::only(Mode::User)
}
