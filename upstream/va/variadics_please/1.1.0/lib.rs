use variadics_please::{all_tuples, all_tuples_enumerated, all_tuples_with_size};

pub trait Label {
    fn label(&self) -> &str;
}

macro_rules! labels {
    ($(#[$attr:meta])* $(($ty:ident, $value:ident)),*) => {
        $(#[$attr])*
        impl<$($ty),*> Label for ($($ty,)*) {
            fn label(&self) -> &str {
                stringify!($($value),*)
            }
        }
    };
}

all_tuples!(#[doc(fake_variadic)] labels, 0, 15, T, v);

pub fn label(pair: &(i8, bool)) -> &str {
    pair.label()
}

pub trait Width {
    const WIDTH: usize;
}

macro_rules! widths {
    ($n:literal, $(($t:ident, $v:ident)),*) => {
        impl<$($t),*> Width for ($($t,)*) {
            const WIDTH: usize = $n;
        }
    };
}

all_tuples_with_size!(widths, 0, 32, T, v);

pub trait First {
    type Item;
    fn first(&self) -> &Self::Item;
}

macro_rules! first {
    (($zero:tt, $head:ident) $(, ($idx:tt, $ty:ident))*) => {
        impl<$head, $($ty),*> First for ($head, $($ty,)*) {
            type Item = $head;
            fn first(&self) -> &Self::Item {
                &self.$zero
            }
        }
    };
}

all_tuples_enumerated!(first, 1, 11, P);

pub fn first_of_three(triple: (i32, bool, u8)) -> i32 {
    *triple.first()
}

pub const EMPTY_WIDTH: usize = <()>::WIDTH;
pub const PAIR_WIDTH: usize = <(i8, bool)>::WIDTH;
