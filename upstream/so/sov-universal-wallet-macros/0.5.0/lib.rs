use sov_universal_wallet::{UniversalWallet, schema::Schema};

pub struct Foreign(u64);

#[derive(UniversalWallet)]
pub struct Payment {
    amount: u64,
    #[sov_wallet(as_ty = "u64")]
    customer: Foreign,
    #[sov_wallet(skip)]
    cache: Option<u8>,
}

pub fn schema() -> Schema {
    Schema::of_single_type::<Payment>().expect("payment schema")
}
