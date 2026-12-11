use adv_linalg_proc_macro::Sealed;

pub trait Sealed {}

#[derive(Sealed)]
pub struct Matrix<T>(pub T);

#[derive(Sealed)]
pub struct Vector;
