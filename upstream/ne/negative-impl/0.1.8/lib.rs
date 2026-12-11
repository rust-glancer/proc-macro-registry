use negative_impl::negative_impl;

pub struct Task;

#[negative_impl]
impl !Send for Task {}
#[negative_impl]
impl !Sync for Task {}
#[negative_impl]
impl !::core::marker::Unpin for Task {}
#[negative_impl]
impl !::core::panic::UnwindSafe for Task {}
#[negative_impl]
impl !::core::panic::RefUnwindSafe for Task {}

pub struct GenericTask<T>(pub T);

#[negative_impl]
impl<T> !Sync for GenericTask<T> where T: Clone {}
