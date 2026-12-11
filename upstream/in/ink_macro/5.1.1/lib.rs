#[ink::scale_derive(Encode, Decode, TypeInfo)]
pub struct Amount(pub u128);

#[ink::event(anonymous)]
pub struct Changed {
    #[ink(topic)]
    pub amount: u128,
}

#[cfg(test)]
mod tests {
    #[ink::test]
    fn accounts_are_available() {
        let accounts = ink::env::test::default_accounts::<ink::env::DefaultEnvironment>();
        assert_ne!(accounts.alice, accounts.bob);
    }
}

pub const DIGEST: [u8; 32] = ink::blake2x256!("set_value");
pub const SELECTOR_BYTES: [u8; 4] = ink::selector_bytes!("set_value");
pub const SELECTOR: u32 = ink::selector_id!("set_value");
