use yoke::Yokeable;

#[derive(Yokeable)]
pub struct Text<'data>(pub &'data str);

pub fn shorter<'a>(value: &'a Text<'static>) -> &'a Text<'a> {
    value.transform()
}

#[derive(Yokeable)]
pub struct Owned<T>(pub T);

pub fn same<'a, T: Clone + 'static>(value: &'a Owned<T>) -> &'a Owned<T> {
    value.transform()
}
