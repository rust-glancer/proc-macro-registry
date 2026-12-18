use core::mem::MaybeUninit;

use wincode::{SchemaRead, SchemaWrite, UninitBuilder, config::DefaultConfig, containers, len::BincodeLen};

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

#[derive(SchemaRead, SchemaWrite, UninitBuilder)]
pub struct Packet<T, C: Default>
where
    T: Clone,
{
    pub payload: Vec<T>,
    #[wincode(skip)]
    pub cache: C,
}

#[derive(SchemaRead, SchemaWrite)]
pub enum Data<T, const N: usize = 16> {
    Bytes([T; N]),
    None,
}

#[derive(SchemaRead)]
pub struct Name<'a>(pub &'a str);

pub fn initialize_packet() {
    let mut memory = MaybeUninit::<Packet<u32, bool>>::uninit();
    let mut packet =
        PacketUninitBuilder::<u32, bool, DefaultConfig>::from_maybe_uninit_mut(&mut memory);
    packet.write_payload(vec![1, 2]).write_cache(true);
    use_schema::<Packet<u32, bool>>();
    use_schema::<Data<u8>>();
}

#[derive(SchemaWrite, SchemaRead)]
pub struct Wrapper<T> {
    #[wincode(with = "containers::Vec<_, BincodeLen>")]
    inner: Vec<T>,
}

#[derive(UninitBuilder)]
pub struct Label<'a> {
    pub name: &'a str,
}

pub fn fill_name<'bytes, 'storage>(
    buf: &'storage mut MaybeUninit<Label<'bytes>>,
    name: &'bytes str,
) -> LabelUninitBuilder<'bytes, 'storage, DefaultConfig> {
    let mut label = LabelUninitBuilder::<DefaultConfig>::from_maybe_uninit_mut(buf);
    label.write_name(name);
    label
}

pub fn try_initialize() -> wincode::ReadResult<()> {
    use_schema::<Wrapper<u32>>();
    let mut storage = MaybeUninit::<Message>::uninit();
    let mut item = MessageUninitBuilder::<DefaultConfig>::from_maybe_uninit_mut(&mut storage);
    item.read_code(&[0, 0, 0, 0][..])?;
    item.finish();
    Ok(())
}

#[derive(SchemaRead)]
pub struct Bytes(pub &'static str);

pub struct Context;

#[derive(SchemaRead)]
#[wincode(context = "Context")]
pub struct View<'a, T: 'static> {
    pub data: &'a T,
}

#[derive(SchemaRead)]
#[wincode(context = "()")]
pub struct Envelope<T, U> {
    #[wincode(context)]
    pub payload: T,
    pub tag: U,
}
