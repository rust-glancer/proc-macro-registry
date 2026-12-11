use radix_common::prelude::*;

#[derive(ScryptoSbor, ScryptoEvent, ScryptoSborAssertion)]
#[sbor_assert(fixed("EXPR: sbor::schema::SingleTypeSchema::for_type::<Event>()"))]
pub struct Event {
    pub count: u32,
    #[sbor(skip)]
    pub cache: bool,
}

#[derive(ManifestSbor)]
pub enum ManifestMode {
    #[sbor(discriminator(10))]
    Idle,
    #[sbor(discriminator(20))]
    Active,
}

#[derive(ScryptoSbor)]
#[sbor(transparent)]
pub struct TransparentCount(pub u32);
