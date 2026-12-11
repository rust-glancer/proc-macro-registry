use fill_array::fill;

pub const BUTTONS: [u32; 3] = fill![42; 3];

const COUNT: usize = 4;

pub fn owned(counter: &mut u32) -> [String; COUNT] {
    fill![{
        *counter += 1;
        counter.to_string()
    }; COUNT]
}
