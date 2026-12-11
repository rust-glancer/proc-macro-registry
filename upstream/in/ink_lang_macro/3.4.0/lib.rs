#[cfg(test)]
mod tests {
    #[ink_lang::test]
    fn runs_off_chain() {
        let result = 2 + 2;
        assert_eq!(result, 4);
    }
}

pub const HASH: [u8; 32] = ink_lang::blake2x256!("greet");
pub const SELECTOR: u32 = ink_lang::selector_id!("greet");
pub const SELECTOR_BYTES: [u8; 4] = ink_lang::selector_bytes!("greet");
