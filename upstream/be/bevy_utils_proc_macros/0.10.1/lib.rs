use bevy_utils_proc_macros::all_tuples;

pub trait Names {
    fn names(&self) -> &str;
}

macro_rules! names {
    ($(($t:ident, $v:ident)),*) => {
        impl<$($t),*> Names for ($($t,)*) {
            fn names(&self) -> &str {
                stringify!($($v),*)
            }
        }
    };
}

all_tuples!(names, 0, 15, T, v);

pub fn pair_names(pair: &(i8, bool)) -> &str {
    pair.names()
}
