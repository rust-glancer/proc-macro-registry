pub struct Vector<T> {
    pub x: T,
    pub y: T,
    pub z: T,
}

const FLOOR: i32 = 0;

impl Vector<i32> {
    proc_vector::fn_simple_as!(u32);
    proc_vector::fn_lower_bounded_as!(i32, u16, FLOOR);
}
