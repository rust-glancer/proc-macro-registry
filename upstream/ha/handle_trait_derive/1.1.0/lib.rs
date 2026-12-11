use handle_trait::Handle;

#[derive(Clone, Handle)]
pub struct Shared<T: Clone> {
    pub value: T,
}
