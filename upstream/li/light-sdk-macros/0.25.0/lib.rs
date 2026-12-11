use borsh::BorshSerialize;
use light_sdk::{AnchorDiscriminator, LightDiscriminator, LightHasher, LightHasherSha};

#[derive(LightDiscriminator)]
pub struct Account {
    pub count: u64,
}

#[derive(AnchorDiscriminator)]
pub struct AnchorAccount(pub u64);

#[derive(LightHasher)]
pub struct Record {
    first: u64,
    #[skip]
    excluded: String,
    second: u64,
}

#[derive(BorshSerialize, LightHasherSha)]
pub struct ShaRecord {
    value: u64,
}

mod compression {
    use borsh::{BorshDeserialize, BorshSerialize};
    use light_account::LightDiscriminator;
    use light_sdk_macros::{CompressAs, HasCompressionInfo};

    #[derive(
        Clone,
        Default,
        BorshDeserialize,
        BorshSerialize,
        light_sdk_macros::LightDiscriminator,
        CompressAs,
        HasCompressionInfo,
    )]
    #[compress_as(count = 0)]
    pub struct CompressionRecord {
        count: u32,
        compression_info: Option<light_account::CompressionInfo>,
    }
}
