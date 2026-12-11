use grpc_build_core::NamedMessage;

#[derive(NamedMessage)]
#[name = "warehouse.v1.Bin"]
pub struct Bin {
    pub id: u64,
}

pub const BIN_NAME: &str = Bin::NAME;
