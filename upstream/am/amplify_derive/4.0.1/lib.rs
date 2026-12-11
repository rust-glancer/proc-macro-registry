use amplify::{
    AsAny as AnyView, Display as Formatted, Error as Failure, From as Converts,
    Getters as Accessors, Wrapper as Wrap, WrapperMut as WrapMut,
};

#[derive(AnyView, Converts, Wrap, WrapMut)]
#[wrapper(Deref)]
#[wrapper_mut(DerefMut)]
pub struct Counter(u32);

#[derive(Formatted, Failure, Debug)]
#[display("network error")]
pub struct StateError;

#[derive(Converts)]
pub enum Message {
    #[from]
    Number(u32),
    Text(String),
}

#[derive(Accessors)]
pub struct Settings {
    value: String,
    #[getter(all)]
    count: u32,
}

#[test]
fn aliases_expose_the_generated_traits_and_methods() {
    let mut counter = Counter::from(3);
    *counter = 5;
    assert_eq!(*counter.as_ref(), 5);
    assert_eq!(*counter.as_inner(), 5);
    assert_eq!(
        counter.as_any().downcast_ref::<Counter>().map(|c| **c),
        Some(5)
    );

    let error = StateError;
    assert_eq!(String::from(error), "network error");
    assert!(matches!(Message::from(3), Message::Number(3)));

    let mut settings = Settings {
        value: "name".into(),
        count: 1,
    };
    *settings.count_mut() += 1;
    assert_eq!(
        (
            settings.value().as_str(),
            settings.count(),
            *settings.count_ref()
        ),
        ("name", 2, 2)
    );
}

#[derive(Wrap, WrapMut)]
#[wrapper(MathOps, BitAnd)]
#[wrapper_mut(MathAssign)]
pub struct Level(i32);

pub fn combine_levels(current: Level, incoming: Level, reduction: Level) -> Level {
    let mut next = current + incoming;
    next -= reduction;
    -next
}
