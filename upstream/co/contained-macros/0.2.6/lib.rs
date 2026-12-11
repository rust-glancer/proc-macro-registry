use contained_macros::{binary_wrapper, unary_wrapper};

pub struct Wrapper<T>(pub T);

binary_wrapper! { impl Wrapper { Add.add, Sub.sub } }
unary_wrapper! { impl Wrapper { Neg.neg } }

pub struct Named<T> {
    pub value: T,
}

binary_wrapper! { impl Named.value { Mul.mul } }
unary_wrapper! { impl Named.value { Not.not } }
