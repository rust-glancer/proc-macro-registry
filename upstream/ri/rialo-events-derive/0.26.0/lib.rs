use rialo_events_core::RialoEvent as Event;

#[derive(Event)]
pub struct Reading {
    #[topic]
    label: String,
    count: u32,
}

#[derive(Event)]
pub struct Plain {
    count: u32,
}

#[test]
fn event_map_conversions_and_topic_methods() {
    use rialo_events_core::event_types::{AttributeMap, AttributeValue};

    let e = Reading {
        label: String::from("a"),
        count: 4,
    };
    let attributes: AttributeMap<String, AttributeValue> = (&e).into();
    assert!(attributes.get("count").is_some());
    assert!(e.instance_topic().ends_with("::Reading::a"));
    assert!(e
        .to_attribute_map_with_dynamic_topic()
        .get("topic")
        .is_some());
    assert!(Plain::topic().ends_with("::Plain"));
}
