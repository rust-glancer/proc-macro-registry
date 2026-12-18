use twenty_first::prelude::BFieldCodec;

#[derive(BFieldCodec)]
pub struct Record {
    pub count: u64,
    #[bfield_codec(ignore)]
    pub cached: usize,
}

#[derive(BFieldCodec)]
pub enum Data {
    Empty,
    Filled(u32),
}

#[derive(BFieldCodec)]
pub struct Unit;
