use struct_iterable::{Iterable, Iterable as Fields};

#[derive(Fields)]
pub struct Stats {
    count: u32,
    label: String,
}

#[test]
fn iteration_preserves_field_order_and_uses_any() {
    let stats = Stats {
        count: 7,
        label: String::from("active"),
    };
    let fields: Vec<_> = Iterable::iter(&stats).collect();
    assert_eq!(fields[0].0, "count");
    assert_eq!(fields[0].1.downcast_ref::<u32>(), Some(&7));
    assert_eq!(fields[1].0, "label");
}
