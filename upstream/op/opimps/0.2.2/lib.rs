pub struct Amount(pub i32);

#[opimps::impl_uni_op(core::ops::Neg)]
fn neg(self: Amount) -> i32 {
    -self.0
}

#[opimps::impl_uni_ops(core::ops::Not)]
fn not(self: Amount) -> bool {
    self.0 == 0
}

#[opimps::impl_op(core::ops::Add)]
fn add(self: Amount, rhs: i32) -> i32 {
    self.0 + rhs
}

#[opimps::impl_ops(core::ops::Sub)]
fn sub(self: Amount, rhs: Amount) -> i32 {
    self.0 - rhs.0
}

#[opimps::impl_ops_rprim(core::ops::Mul)]
fn mul(self: Amount, rhs: i32) -> i32 {
    self.0 * rhs
}

#[opimps::impl_ops_lprim(core::ops::Div)]
fn div(self: i32, rhs: Amount) -> i32 {
    self / rhs.0
}

#[opimps::impl_op_assign(core::ops::SubAssign)]
fn sub_assign(self: Amount, rhs: i32) {
    self.0 -= rhs;
}

#[opimps::impl_ops_assign(core::ops::AddAssign)]
fn add_assign(self: Amount, rhs: Amount) {
    self.0 += rhs.0;
}
