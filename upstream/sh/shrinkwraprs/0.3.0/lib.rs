#[derive(shrinkwraprs::Shrinkwrap)]
pub struct Number<T>(pub T);

#[derive(shrinkwraprs::Shrinkwrap)]
#[shrinkwrap(mutable, transformers)]
pub struct Wrapped {
    tag: u8,
    #[shrinkwrap(main_field)]
    pub value: String,
}

pub fn append(wrapper: &mut Wrapped) -> &str {
    wrapper.push('!');
    wrapper.as_ref()
}

pub fn measure(wrapper: Wrapped) -> usize {
    wrapper.siphon(|value| value.len())
}
