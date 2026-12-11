use factrs::{
    containers::Factor,
    dtype, fac,
    linalg::{Const, ForwardProp, Numeric, VectorX},
    residuals::{BetweenResidual, PriorResidual, Residual1},
    robust::Huber,
    symbols::X,
    traits::Variable,
    variables::SE3,
};

pub fn unary() -> Factor {
    fac![PriorResidual::new(SE3::identity()), X(0), 0.2 as cov]
}

pub fn binary() -> Factor {
    fac![
        BetweenResidual::new(SE3::identity()),
        [X(0), X(1)],
        (0.1, 0.3) as std,
        Huber::default(),
    ]
}

#[derive(Clone, Debug)]
pub struct ZResidual {
    pub value: dtype,
}

#[factrs::mark]
impl Residual1 for ZResidual {
    type Differ = ForwardProp<Const<6>>;
    type V1 = SE3;
    type DimIn = Const<6>;
    type DimOut = Const<1>;

    fn residual1<T: Numeric>(&self, value: SE3<T>) -> VectorX<T> {
        VectorX::from_element(1, T::from(self.value) - value.xyz().z)
    }
}
