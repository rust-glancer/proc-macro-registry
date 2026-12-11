use pi_proc_macros::all_tuples;

pub trait TupleLen {
    const LEN: usize;
}

macro_rules! tuple_len {
    () => { impl TupleLen for () { const LEN: usize = 0; } };
    ($($item:ident),+) => {
        impl<$($item),+> TupleLen for ($($item,)*) {
            const LEN: usize = 0 $(+ { let _ = stringify!($item); 1 })*;
        }
    };
}

all_tuples!(tuple_len, 0, 3, P);
