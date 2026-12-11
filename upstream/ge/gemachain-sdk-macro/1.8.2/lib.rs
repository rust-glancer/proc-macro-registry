pub mod program_id {
    gemachain_program::declare_id!("11111111111111111111111111111111");
}

pub mod previous_program {
    gemachain_program::declare_deprecated_id!("Config1111111111111111111111111111111111111");
}

pub mod sdk_id {
    gemachain_sdk::declare_id!(gemachain_sdk::pubkey::Pubkey::new_from_array([7; 32]));
}

pub mod previous_sdk_id {
    gemachain_sdk::declare_deprecated_id!("Vote111111111111111111111111111111111111111");
}

gemachain_sdk::pubkeys!(
    known_keys,
    [
        "11111111111111111111111111111111",
        "Config1111111111111111111111111111111111111",
    ]
);
