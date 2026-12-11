use core::mem::MaybeUninit;

use wincode::{SchemaRead, SchemaWrite, UninitBuilder};

#[derive(SchemaRead, SchemaWrite, UninitBuilder)]
pub struct Message {
    pub code: u32,
}

#[derive(SchemaRead, SchemaWrite)]
pub struct Skipped {
    pub code: u32,
    #[wincode(skip)]
    pub temporary: String,
}

pub fn use_schema<'de, T>()
where
    T: SchemaRead<'de, wincode::config::DefaultConfig, Dst = T>
        + SchemaWrite<wincode::config::DefaultConfig, Src = T>,
{
}

pub fn initialize() {
    let mut bytes = MaybeUninit::<Message>::uninit();
    let mut builder =
        MessageUninitBuilder::<wincode::config::DefaultConfig>::from_maybe_uninit_mut(&mut bytes);
    builder.write_code(1);
    assert!(builder.is_init());
    use_schema::<Message>();
}
