#[derive(impartial_ord::ImpartialOrd, Ord, PartialEq, Eq)]
pub struct Key(u32);

#[derive(impartial_ord::ImpartialOrd, Ord, PartialEq, Eq)]
pub enum Choice<T, U>
where
    T: Clone,
    U: Eq,
{
    Left(T),
    Right(U),
}
