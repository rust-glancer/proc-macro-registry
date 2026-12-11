use capnp_conv::capnp_conv;

#[derive(Clone, Copy)]
pub enum WireStatus {
    Ready,
    Pending,
}

#[capnp_conv(WireStatus)]
pub enum Status {
    Ready,
    Pending,
}
