use savefile::prelude::{
    Savefile as FileRecord, SavefileIntrospectOnly as InspectRecord,
    SavefileNoIntrospect as CodecRecord,
};
use savefile_derive::{savefile_abi_export as export_impl, savefile_abi_exportable as abi_trait};

#[derive(FileRecord, Eq, PartialEq, Debug)]
pub struct Reading {
    value: u32,
    #[savefile_ignore]
    #[savefile_default_fn = empty_label]
    label: String,
}

fn empty_label() -> String {
    String::new()
}

#[derive(CodecRecord)]
pub enum Signal {
    Low,
    High(u8),
}

#[derive(InspectRecord)]
pub struct DisplayRow {
    label: String,
    #[savefile_introspect_ignore]
    _hidden: u32,
}

#[abi_trait(version = 0)]
pub trait Counter {
    fn add(&self, amount: u32) -> u32;
}

#[derive(Default)]
pub struct CounterImpl;

impl Counter for CounterImpl {
    fn add(&self, amount: u32) -> u32 {
        amount + 1
    }
}

export_impl!(CounterImpl, Counter);

#[test]
fn savefile_derives_and_native_abi_traits() {
    use savefile::{load_from_mem, save_to_mem, Introspect};
    use savefile_abi::{AbiExportable, AbiExportableImplementation};

    let reading = Reading {
        value: 7,
        label: String::new(),
    };
    let bytes = save_to_mem(0, &reading).unwrap();
    assert_eq!(load_from_mem::<Reading>(&bytes, 0).unwrap(), reading);
    let row = DisplayRow {
        label: "sample".into(),
        _hidden: 2,
    };
    assert_eq!(row.introspect_len(), 1);
    assert_eq!(<dyn Counter as AbiExportable>::get_latest_version(), 0);
    assert_eq!(
        <CounterImpl as AbiExportableImplementation>::new().add(2),
        3
    );
}
