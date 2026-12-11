use thread_aware::{Thread, ThreadAware};

#[derive(ThreadAware)]
pub struct Payload {
    value: u64,
}

#[derive(ThreadAware)]
pub struct Wrapper {
    payload: Payload,
    #[thread_aware(skip)]
    length: usize,
}

#[derive(ThreadAware)]
pub struct Pair(#[thread_aware(skip)] String, Payload);

pub fn relocate(from: Option<&Thread>, to: &Thread, wrapper: &mut Wrapper) {
    wrapper.relocate(from, to);
}
