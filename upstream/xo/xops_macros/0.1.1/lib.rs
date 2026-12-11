use std::ops::Mul;
use xops::binop;

#[derive(Clone)]
pub struct Left(pub i32);
#[derive(Clone)]
pub struct Right(pub i32);
pub struct Product(pub i32);

#[binop(commute, refs_clone)]
impl Mul<Right> for Left {
    type Output = Product;

    fn mul(self, rhs: Right) -> Self::Output {
        Product(self.0 * rhs.0)
    }
}
