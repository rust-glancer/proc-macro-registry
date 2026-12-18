use count_macro::{count, wrapping_count};

pub const VALUES: [u32; 4] = count!([_int_, _int_, _int_, _int_]);

pub fn wrapped() -> Vec<u32> {
    wrapping_count!(vec![_int_, _int_, _int_])
}

pub fn booleans() -> bool_vec::BoolVec {
    bool_vec::boolvec![true, false, true]
}
