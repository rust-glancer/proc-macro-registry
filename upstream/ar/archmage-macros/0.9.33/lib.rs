#[archmage::arcane]
pub fn vector(_token: archmage::X64V3Token, byte: u8) -> u8 {
    byte
}

#[archmage::simd_fn]
pub fn vector_legacy(_token: archmage::X64V3Token, byte: u8) -> u8 {
    byte
}

#[archmage::token_target_features_boundary]
pub fn vector_boundary(_token: archmage::X64V3Token, byte: u8) -> u8 {
    byte
}

mod wire {
    #[archmage::rite(v3, default)]
    pub fn encode(byte: u8) -> u16 {
        byte.into()
    }

    #[archmage::token_target_features(neon, default)]
    pub fn encode_arm(byte: u8) -> u16 {
        byte.into()
    }

    #[archmage::attune(make(_scalar_t))]
    pub fn proof_encode(byte: u8) -> u16 {
        byte.into()
    }
}

pub fn signatures(byte: u8) -> [u16; 6] {
    [
        archmage::attuned!(wire::proof_encode(byte), [_scalar_t]),
        archmage::reattune!(wire::proof_encode(byte), [_scalar_t]),
        archmage::incant!(wire::encode(byte), [default]),
        archmage::simd_route!(wire::encode(byte), [default]),
        archmage::dispatch_variant!(wire::encode(byte), [default]),
        wire::encode_arm_default(byte),
    ]
}
