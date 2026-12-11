#[typekin::nominal]
pub struct Port(u16);

#[typekin::nominal(with = display)]
pub struct DisplayPort(u16);

pub const fn port_value() -> u16 {
    Port::make(80).raw()
}

pub fn display_port() -> String {
    DisplayPort::make(80).to_string()
}
