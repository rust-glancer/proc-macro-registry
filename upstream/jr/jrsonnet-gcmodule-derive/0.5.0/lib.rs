use jrsonnet_gcmodule::{Acyclic, Trace, Tracer};

#[derive(Trace)]
pub struct Node<T: Trace> {
    child: T,
    #[trace(skip)]
    _cache: usize,
    #[trace(with(trace_local))]
    value: String,
    #[trace(tracking(ignore))]
    name: String,
}

fn trace_local(value: &String, tracer: &mut Tracer) {
    value.trace(tracer);
}

#[derive(Trace)]
pub enum Item {
    #[trace(tracking(force))]
    Named(String),
    Unit,
}

#[derive(Acyclic)]
pub enum Stable<T: 'static> {
    Named { value: T },
    Tuple(u32),
}

pub fn has_acyclic_trace() -> bool {
    !Stable::<u32>::is_type_tracked()
}
