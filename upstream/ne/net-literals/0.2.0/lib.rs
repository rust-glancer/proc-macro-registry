use net_literals::{addr, addrv4, addrv6, ip, ipv4, ipv6};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV4, SocketAddrV6};

pub const IP: IpAddr = ip!("192.0.2.7");
pub const IPV4: Ipv4Addr = ipv4!("192.0.2.7");
pub const IPV6: Ipv6Addr = ipv6!("2001:db8::7");
pub const ADDR: SocketAddr = addr!("192.0.2.7:8080");
pub const ADDRV4: SocketAddrV4 = addrv4!("192.0.2.7:8080");
pub const ADDRV6: SocketAddrV6 = addrv6!("[2001:db8::7]:8080");
