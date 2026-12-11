use a2lfile::a2ml_specification;

a2ml_specification! {
    <SimpleSpec>
    block "IF_DATA" struct Data {
        uint month;
        uint day;
    };
}

pub fn value() -> SimpleSpec {
    SimpleSpec::new(12, 10)
}
