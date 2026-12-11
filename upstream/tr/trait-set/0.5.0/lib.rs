trait_set::trait_set! {
    pub trait ThreadSafe = Send + Sync;
    pub trait ThreadSafeIterator<T> = ThreadSafe + Iterator<Item = T>;
    pub trait ThreadSafeBytesIterator = ThreadSafeIterator<u8>;
}

pub fn total(values: impl ThreadSafeBytesIterator) -> u64 {
    values.map(u64::from).sum()
}

trait_set::trait_set! {
    pub trait ClonedItems<T: Clone> = Iterator<Item = T>;
    #[cfg(any())]
    pub trait Hidden = Send;
}

pub fn next<T: Clone>(mut items: impl ClonedItems<T>) -> Option<T> {
    items.next()
}
