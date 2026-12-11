use unconst_trait_impl::unconst_trait_impl;

pub struct Counter(pub u32);

pub trait Value {
    fn get(&self) -> u32;
}

unconst_trait_impl! {
    impl const Value for Counter {
        fn get(&self) -> u32 { self.0 }
    }
}

pub struct Wrap<T: ?Sized>(pub Box<T>);
pub trait Marker {}
pub trait Bound {}

unconst_trait_impl! {
    impl<T: ~const Bound + ?Sized> const Marker for Wrap<T> {}
}
