#[gat_std::gatify]
pub fn loop_values(values: Vec<u8>) {
    for value in values {
        let _ = value;
    }
}

#[gat_std::gatify]
pub fn set(mut values: Vec<u8>, index: usize) {
    values[index] = 3;
}
