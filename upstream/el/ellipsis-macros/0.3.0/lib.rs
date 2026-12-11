pub mod literal {
    use ellipsis_macros::declare_id;
    use solana_program::pubkey::Pubkey;

    declare_id!("11111111111111111111111111111111");
}

pub mod expression {
    use ellipsis_macros::declare_id;
    use solana_program::pubkey::Pubkey;

    declare_id!(Pubkey::new_from_array([1; 32]));
}

pub mod address {
    use solana_program::pubkey::Pubkey;

    ellipsis_macros::declare_pda!(
        "F46iAvcTENE8BBpSaQnumRw868p9o37AFhFvBkfKqu1e",
        "9BoN4yBYwH63LFM9fDamaHK62YjM56hWYZqok7MnAakJ",
        "hello"
    );

    pub fn address_and_bump() -> (Pubkey, u8) {
        (id(), bump())
    }
}
