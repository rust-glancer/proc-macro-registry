use core::net::IpAddr;
use rubedo::sugar::ip;

pub fn addresses() -> [IpAddr; 4] {
    [ip!(), ip!(192, 0, 2, 1), ip!(192.0.2 .1), ip!("192.0.2.1")]
}
