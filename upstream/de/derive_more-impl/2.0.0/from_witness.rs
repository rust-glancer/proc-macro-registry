#[derive(derive_more::From)]
struct Wrapper<T>(T);

#[derive(derive_more::From)]
struct Record {
    name: String,
    count: usize,
}

#[derive(derive_more::From)]
enum Event {
    #[from]
    Empty,
    Pair(u32, String),
}

#[derive(derive_more::From)]
#[from(&str, String)]
struct Label(String);

#[derive(derive_more::From)]
#[from(forward)]
struct Forwarded(String);

#[test]
fn field_and_explicit_conversions() {
    assert_eq!(Wrapper::from(7).0, 7);
    let record = Record::from((String::from("count"), 2));
    assert_eq!((record.name.as_str(), record.count), ("count", 2));
    assert!(matches!(Event::from(()), Event::Empty));
    let _ = Event::Pair(1, String::new());
    assert_eq!(Label::from("label").0, "label");
    assert_eq!(Forwarded::from("forward").0, "forward");
}
