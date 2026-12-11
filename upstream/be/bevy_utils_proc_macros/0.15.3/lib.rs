use bevy_utils_proc_macros::{all_tuples, all_tuples_with_size};

pub trait TupleMarker {}

macro_rules! mark_tuple {
    ($($t:ident),*) => {
        impl<$($t),*> TupleMarker for ($($t,)*) {}
    };
}

all_tuples!(mark_tuple, 1, 3, T);

pub trait TupleLength {
    const LENGTH: usize;
}

macro_rules! size_tuple {
    ($length:literal, $(($t:ident, $v:ident)),*) => {
        impl<$($t),*> TupleLength for ($($t,)*) {
            const LENGTH: usize = $length;
        }
    };
}

all_tuples_with_size!(size_tuple, 1, 3, T, v);

pub const TRIPLE: usize = <(u8, u8, u8)>::LENGTH;
