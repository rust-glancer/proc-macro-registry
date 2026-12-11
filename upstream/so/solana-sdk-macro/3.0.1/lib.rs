#![cfg(test)]
#![allow(deprecated)]

use solana_sdk::pubkey::Pubkey;

mod declared {
    solana_sdk::declare_id!("11111111111111111111111111111111");
}

mod deprecated {
    const OLD_ID: solana_sdk::pubkey::Pubkey = solana_sdk::pubkey::Pubkey::new_from_array([5; 32]);
    solana_sdk::declare_deprecated_id!(OLD_ID);
}

solana_sdk::pubkeys!(one, ["11111111111111111111111111111111"]);
solana_sdk::pubkeys!(
    two,
    [
        "11111111111111111111111111111111",
        "11111111111111111111111111111111"
    ]
);

#[derive(solana_sdk_macro::CloneZeroed)]
struct Entry {
    height: u64,
}

#[test]
fn public_key_declarations_and_clone_signatures() {
    const ID: Pubkey = declared::id();
    let _: &Pubkey = &deprecated::ID;
    let _: fn() -> Pubkey = deprecated::id;
    let _: fn() -> Pubkey = one;
    let _: fn() -> Vec<Pubkey> = two;

    assert!(declared::check_id(&ID));
    assert!(deprecated::check_id(&deprecated::id()));
    assert_eq!(Entry { height: 4 }.clone().height, 4);
}
