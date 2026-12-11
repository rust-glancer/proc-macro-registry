use bevy_tnua::TnuaScheme;
use bevy_tnua::builtins::{TnuaBuiltinJump, TnuaBuiltinWalk};
use bevy_tnua::control_helpers::TnuaActionSlots;

#[derive(TnuaScheme)]
#[scheme(basis = TnuaBuiltinWalk)]
pub enum Controls {
    Jump(TnuaBuiltinJump),
    #[scheme(same_trigger(Jump))]
    Dash(TnuaBuiltinJump, u32),
}

#[derive(TnuaActionSlots)]
#[slots(scheme = Controls, ending(Dash))]
pub struct Counts {
    #[slots(Jump)]
    pub jumps: usize,
}
