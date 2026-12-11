use wasmtime::component::{ComponentType, Lift, Lower, flags};

flags! {
    Permissions {
        #[component(name = "read")]
        const READ;
        const WRITE;
    }
}

#[derive(ComponentType, Lift, Lower)]
#[component(record)]
pub struct Record {
    #[component(name = "display-name")]
    pub name: String,
}

use wasmtime as runtime;

#[derive(ComponentType, Lift, Lower)]
#[component(record)]
#[component(wasmtime_crate = crate::runtime)]
pub struct AliasedRecord {
    pub value: u32,
}

pub fn has_permissions(input: Permissions) -> bool {
    let _: [u32; 1] = input.as_array();
    input.contains(Permissions::READ | Permissions::WRITE)
}

pub fn check_record_traits<T: ComponentType + Lift + Lower>(record: T) -> T {
    record
}

pub fn roundtrip(record: Record, permissions: Permissions) -> (Record, Permissions) {
    (
        check_record_traits(record),
        check_record_traits(permissions),
    )
}

pub fn aliased_record(record: AliasedRecord) -> AliasedRecord {
    check_record_traits(record)
}
