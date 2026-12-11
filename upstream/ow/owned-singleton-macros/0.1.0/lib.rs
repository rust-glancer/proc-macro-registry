#[owned_singleton::Singleton(Send, Sync)]
pub static mut Counter: u16 = 0;

#[owned_singleton::Singleton]
pub static Capacity: usize = 8;

pub fn capacity(handle: &Capacity) -> usize {
    **handle
}
