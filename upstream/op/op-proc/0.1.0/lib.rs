pub const ARRAY: [usize; 3] = op_proc::array!(3, index, { index + 3 });

pub fn tuple() -> (usize, usize) {
    op_proc::tuple!(2, index, { index + 1 })
}
