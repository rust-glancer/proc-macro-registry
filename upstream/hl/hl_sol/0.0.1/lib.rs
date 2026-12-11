use hl_sol::sol;

sol! {
    #[multisig]
    struct Change {
        hyperliquidChain: string,
        amount: uint64,
    }
}

pub fn transfer_main(chain: String, amount: u64) -> Change {
    Change {
        hyperliquidChain: chain,
        amount,
    }
}
