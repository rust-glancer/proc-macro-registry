use mpi::datatype::{DatatypeRef, Equivalence};

#[derive(Equivalence)]
pub struct Packet {
    flags: u32,
    measures: [(u8, f64); 2],
}

#[derive(Equivalence)]
pub struct TuplePacket((u16, u8), f64);

pub mod network {
    pub use mpi;
}

#[derive(Equivalence)]
#[mpi(crate = "network::mpi")]
pub struct Aliased(u32);

#[derive(Equivalence)]
pub struct Marker;

pub fn check<T: Equivalence<Out = DatatypeRef<'static>>>() {}

pub fn signatures() {
    check::<Packet>();
    check::<Marker>();
    check::<TuplePacket>();
    check::<Aliased>();
}
