use op_result::{op_result, output};

#[op_result]
pub fn add<T, U>(lhs: T, rhs: U) -> output!(T + U)
where
    [(); T + U]:,
{
    lhs + rhs
}

#[op_result]
pub fn sub<T, U>(lhs: T, rhs: U) -> output!(T - U)
where
    (): IsDefined<{ T - U }>,
{
    lhs - rhs
}

pub type Sum = output!(std::primitive::u32 + std::primitive::u32);
