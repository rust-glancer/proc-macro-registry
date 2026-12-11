#[impl_tools::impl_default(Colour::Blue)]
pub enum Colour {
    Red,
    Blue,
}

#[impl_tools::autoimpl(Clone, Copy, Debug)]
pub struct Pair(pub u32, pub u32);

#[impl_tools::split_impl(for str)]
trait Length {
    fn length(&self) -> usize {
        self.len()
    }
}

impl_tools::impl_scope! {
    #[impl_default]
    pub struct Account {
        level: u32 = 2,
    }
    impl Self {
        pub fn level(&self) -> u32 {
            self.level
        }
    }
}

#[impl_tools::impl_self]
mod Counter {
    pub struct Counter {
        count: u32,
    }
    impl Self {
        pub fn count(&self) -> u32 {
            self.count
        }
    }
}

pub fn main_values() -> (usize, u32) {
    let value = impl_tools::impl_anon! {
        struct(u32 = 3);
        impl Self {
            fn value(&self) -> u32 {
                self.0
            }
        }
    };
    ("hello".length(), value.value())
}

#[impl_tools::impl_default(Self(T::default()) where T: Default)]
pub struct Settings<T>(pub T)
where
    T: Clone;

pub fn default_settings() -> Settings<u32> {
    Settings::default()
}
