use implicit_clone::ImplicitClone;

#[derive(Clone, ImplicitClone)]
pub enum Choice<'a, T: Clone, U>
where
    U: std::fmt::Debug,
{
    Left(&'a T),
    Right(U),
}

#[derive(Clone, ImplicitClone)]
pub struct Buffer<T, const N: usize>([T; N]);

pub fn duplicate<T: ImplicitClone, const N: usize>(value: &Buffer<T, N>) -> Buffer<T, N> {
    value.implicit_clone()
}
