use amalie::unit::{mat::Matrix, zz::ZZ};
use amalie::{matrix, vec_zz, zz};

pub fn check() -> (ZZ, Vec<ZZ>, Matrix) {
    (zz!(50 + 2), vec_zz![1, 42], matrix![[0, 7], [1, 9]])
}
