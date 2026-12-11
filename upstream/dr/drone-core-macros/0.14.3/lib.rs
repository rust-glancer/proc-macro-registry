use drone_core::bitfield::Bitfield;
use drone_core::token::Token;

#[derive(Clone, Copy, Bitfield)]
#[bitfield(flag(rw, 0), code(r, 1, 7), writeback(w, 8, 8))]
pub struct Status(u16);

drone_core_macros::simple_token!(
    pub struct CounterToken;
);

pub fn signatures(status: &mut Status) -> (bool, u16) {
    status.set_flag().write_writeback(2);
    (status.flag(), status.code())
}

pub fn requires_token<T: Token>() {}

pub fn token_type() {
    requires_token::<CounterToken>();
}
