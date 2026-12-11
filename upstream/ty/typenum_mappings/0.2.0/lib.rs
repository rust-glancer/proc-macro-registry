use typenum_mappings::impl_typenum_mapping;

pub trait Mapped {
    type Array;
}

impl_typenum_mapping! {
    impl<const INDEX: usize = 0..=4> Mapped for #TypeNumName {
        type Array = [u8; INDEX];
    }
}

pub trait Typed<T> {
    type Array;
}

impl_typenum_mapping! {
    impl<const COUNT: usize = 2..4, T: Default> Typed<T> for #TypeNumName {
        type Array = [T; COUNT];
    }
}
