use bitfield_register::BitfieldRegister;

#[bitfield_register_macro::register]
struct Status {
    #[bitfield(at = 0)]
    ready: bool,
    #[bitfield(from = 3, to = 9)]
    count: u8,
}

pub fn status() -> [u8; 2] {
    let mut status = Status::default();
    status.set_ready(true);
    status.set_count(10);
    *status.data()
}
