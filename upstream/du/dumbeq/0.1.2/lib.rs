use dumbeq::DumbEq;

#[derive(DumbEq)]
pub struct Key;

pub fn equal(left: &Key, right: &Key) -> bool {
    left == right
}
