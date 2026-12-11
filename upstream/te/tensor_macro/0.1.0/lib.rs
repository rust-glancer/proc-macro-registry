use tensor_macro::tensor_flatten;

pub fn matrix() -> (Vec<u32>, Vec<usize>) {
    tensor_flatten!([[1, 2], [3, 4]])
}

pub fn vector() -> (Vec<u32>, Vec<usize>) {
    tensor_flatten!([1, 2, 3])
}
