use ic_wire::{
    Wire as ProjectWire, WireSchema as DescribeWire, evolution::Evolve as VersionFields,
};

#[derive(Debug, PartialEq, ProjectWire)]
pub struct Reading {
    count: u32,
    #[wire(id = 2)]
    extra: Option<u16>,
}

#[derive(DescribeWire)]
pub struct FixedReading {
    #[serde(rename = "count")]
    total: u32,
    #[serde(skip)]
    internal: bool,
}

#[derive(VersionFields)]
pub struct AddedFields {
    #[wire(id = 1, required)]
    epoch: u32,
    #[wire(id = 4)]
    rank: Option<u8>,
}

#[derive(VersionFields)]
pub enum State {
    #[wire(id = 1)]
    Waiting,
    #[wire(id = 2)]
    Active(u16),
}

#[test]
fn codec_and_schema_traits_are_available() {
    use ic_wire::{
        Encoding, Limits, WireFieldOrder,
        evolution::{ExtensionLayout, OpenLayout, inline::Fixed},
    };

    fn assert_fixed<T: Fixed>() {}
    fn assert_extensions<T: ExtensionLayout>() {}
    fn assert_open_cases<T: OpenLayout>() {}
    assert_fixed::<FixedReading>();
    assert_extensions::<AddedFields>();
    assert_open_cases::<State>();
    assert_eq!(FixedReading::FIELDS, &[("total", "count")]);

    let limits = Limits::new(32);
    let reading = Reading {
        count: 9,
        extra: Some(3),
    };
    let bytes = ic_wire::encode(&reading, Encoding::Payload, limits).unwrap();
    assert_eq!(
        ic_wire::decode::<Reading>(&bytes, Encoding::Payload, limits).unwrap(),
        reading
    );
}
