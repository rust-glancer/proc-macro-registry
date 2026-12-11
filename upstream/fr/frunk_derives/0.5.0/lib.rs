use frunk::Generic;

#[derive(Generic)]
pub struct Row<'a, T: Clone>
where
    T: 'a,
{
    pub title: &'a str,
    pub value: T,
}

#[derive(Generic)]
pub enum Data<T> {
    Empty,
    Number(u32),
    Pair { left: bool, right: T },
}

pub fn row(input: Row<'static, u16>) -> frunk_core::HList![&'static str, u16] {
    frunk::into_generic(input)
}

pub fn data(
    input: Data<u16>,
) -> frunk_core::Coprod![
    frunk_core::HList![],
    frunk_core::HList![u32],
    frunk_core::HList![bool, u16],
] {
    frunk::into_generic(input)
}
