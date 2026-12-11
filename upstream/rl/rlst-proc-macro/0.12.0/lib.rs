use rlst::{rlst_dynamic_array, rlst_static_array, rlst_static_type};

pub type StackMatrix = rlst_static_type!(f64, 2, 3);

pub fn stacked() -> StackMatrix {
    rlst_static_array!(f64, [2, 3])
}

#[rlst_proc_macro::measure_duration(id = "dynamic array")]
pub fn dynamic() -> rlst::dense::array::DynArray<f64, 2> {
    let shape = [2, 3];
    rlst_dynamic_array!(f64, shape)
}

pub fn aligned() -> rlst::dense::array::AlignedDynArray<f64, 2, 64> {
    rlst_dynamic_array!(f64, [2, 3] | 64)
}
