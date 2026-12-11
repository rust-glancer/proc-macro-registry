use placenew::{place_boxed, place_into};

pub fn boxed() -> Box<[u32; 1024]> {
    place_boxed!([10; 1024], [u32; 1024])
}
