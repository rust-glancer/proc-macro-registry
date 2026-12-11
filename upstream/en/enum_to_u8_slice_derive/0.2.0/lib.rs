use enum_to_u8_slice_derive::EnumToU8;

#[derive(EnumToU8)]
enum State {
    Waiting,
    Déjà = 3,
}

pub fn states() -> (&'static [u8], &'static [u8]) {
    (State::Waiting.enum_to_u8(), State::Déjà.enum_to_u8())
}
