use to_any::ToAny;

#[derive(ToAny)]
pub struct Wrapped<T>(pub T)
where
    T: 'static;

pub fn typed<T: 'static>(value: &Wrapped<T>) -> Option<&Wrapped<T>> {
    value.to_any().downcast_ref()
}
