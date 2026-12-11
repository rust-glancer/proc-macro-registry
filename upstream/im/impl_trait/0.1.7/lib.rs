pub struct Widget;

pub trait Marker {
    fn ready(&self) -> bool;
}

impl_trait::impl_trait! {
    impl Widget {
        pub fn value(&self) -> u8 {
            1
        }

        impl trait Marker {
            fn ready(&self) -> bool {
                true
            }
        }
    }
}
