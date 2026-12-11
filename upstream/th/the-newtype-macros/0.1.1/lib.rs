use the_newtype::Newtype;

#[derive(Newtype)]
pub struct Ref<'a, T>(pub &'a T)
where
    T: Clone;

#[derive(Newtype)]
pub struct Wrapper {
    pub inner: Vec<String>,
}
