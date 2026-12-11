use concat_arrays::concat_arrays;

pub fn literals() -> [u32; 4] {
    concat_arrays!([1, 2], [], [3, 4])
}

pub fn arrays(first: [String; 1], second: [String; 2]) -> [String; 3] {
    concat_arrays!(first, second)
}
