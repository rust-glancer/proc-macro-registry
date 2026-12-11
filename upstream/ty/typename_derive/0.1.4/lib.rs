use typename::TypeName;

#[derive(TypeName)]
pub enum Choice {
    First,
    Last,
}

#[derive(TypeName)]
pub struct Pair<A, B = u32>(pub A, pub B)
where
    A: Copy;

pub fn names() -> [String; 2] {
    [Choice::type_name(), Pair::<u16>::type_name()]
}

#[derive(TypeName)]
pub struct Record<T, const N: usize>(pub [T; N]);

pub fn const_generic_name() -> String {
    Record::<u16, 4>::type_name()
}
