use core::{marker::PhantomData, pin::Pin};
use pin_project::{pin_project, pinned_drop};

#[pin_project]
pub struct Task<T>
where
    T: Send,
{
    #[pin]
    pub state: T,
    count: u32,
}

pub fn borrowed_task<T: Send>(task: Pin<&mut Task<T>>) -> (Pin<&mut T>, &mut u32) {
    let projection = task.project();
    (projection.state, projection.count)
}

pub fn shared_task<T: Send>(task: Pin<&Task<T>>) -> (Pin<&T>, &u32) {
    let projection = task.project_ref();
    (projection.state, projection.count)
}

#[pin_project(project = StateMut)]
pub enum State<T> {
    Waiting,
    Busy(#[pin] T, u8),
    Ready { value: T },
}

pub fn busy<T>(state: Pin<&mut State<T>>) -> Option<(Pin<&mut T>, &mut u8)> {
    match state.project() {
        StateMut::Waiting | StateMut::Ready { .. } => None,
        StateMut::Busy(task, retries) => Some((task, retries)),
    }
}

#[pin_project(project_ref = PairRef, project_replace = Replaced)]
pub struct Pair(#[cfg_attr(all(), pin)] String, u8);

pub fn replaced(value: Pin<&mut Pair>, replacement: Pair) -> (PhantomData<String>, u8) {
    let projection: Replaced = value.project_replace(replacement);
    (projection.0, projection.1)
}

#[pin_project(PinnedDrop)]
pub struct Cleanup {
    #[pin]
    pub state: String,
}

#[pinned_drop]
impl PinnedDrop for Cleanup {
    fn drop(mut self: Pin<&mut Self>) {
        self.as_mut().project().state.clear();
    }
}

#[cfg(feature = "check-negative")]
pub fn wrong_projection<T: Send>(task: Pin<&mut Task<T>>) -> &mut T {
    task.project().state // expected-error E0308
}

#[pin_project(!Unpin, project = PinnedTaskMut)]
pub struct PinnedTask(#[pin] u32);

pub fn pinned(value: Pin<&mut PinnedTask>) -> Pin<&mut u32> {
    let projection: PinnedTaskMut<'_> = value.project();
    projection.0
}

#[pin_project]
struct Moveable<T>(T);

pub fn unmarked_fields_can_move() {
    fn assert_unpin<T: Unpin>() {}
    assert_unpin::<Moveable<core::marker::PhantomPinned>>();
}

#[pin_project(PinnedDrop)]
pub struct Pending<T, const N: usize>
where
    T: Send,
{
    #[pin]
    state: [T; N],
    remaining: usize,
}

#[pinned_drop]
impl<T, const N: usize> PinnedDrop for Pending<T, N>
where
    T: Send,
{
    fn drop(self: core::pin::Pin<&'_ mut Self>) {
        *self.project().remaining = 0;
    }
}
