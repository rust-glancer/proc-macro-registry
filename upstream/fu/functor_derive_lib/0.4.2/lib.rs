use functor_derive::Functor;

#[derive(Functor)]
pub struct Wrapper<T>(pub T);

pub fn measure(input: Wrapper<String>) -> Wrapper<usize> {
    input.fmap(|value| value.len())
}
