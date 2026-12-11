use yoke::Yokeable;

#[derive(Yokeable)]
pub struct Text<'data>(pub &'data str);

pub fn shorter<'a>(value: &'a Text<'static>) -> &'a Text<'a> {
    value.transform()
}

#[derive(Yokeable)]
pub struct Owned<T>(pub T)
where
    T: Clone;

pub fn same<'a, T: Clone + 'static>(value: &'a Owned<T>) -> &'a Owned<T> {
    value.transform()
}

#[derive(Yokeable)]
pub struct Data<'a, T>(pub &'a str, pub T)
where
    T: Clone;

pub fn combined<'a, T: Clone + 'static>(value: &'a Data<'static, T>) -> &'a Data<'a, T> {
    value.transform()
}

#[derive(Yokeable)]
pub struct Pair<T, U>(pub T, pub U)
where
    U: Clone;

pub fn pair<T: 'static, U: Clone + 'static>(value: &Pair<T, U>) -> &Pair<T, U> {
    value.transform()
}
