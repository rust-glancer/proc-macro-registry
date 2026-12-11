#[topo::nested]
pub fn current() -> topo::CallId {
    topo::CallId::current()
}

#[topo::nested(slot = "name")]
pub fn named(name: &str) -> topo::CallId {
    topo::CallId::current()
}
