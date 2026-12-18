use into_inner::IntoInner;

#[derive(IntoInner)]
pub struct Wrapped<T = u32>(pub T)
where
    T: Copy;

pub fn via_trait(value: Wrapped) -> u32 {
    <Wrapped as IntoInner>::into_inner(value)
}

pub fn via_method(value: Wrapped) -> u32 {
    value.into_inner()
}
