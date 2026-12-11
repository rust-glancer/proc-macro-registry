use sp_api::__private::{ApiError, BlockT};

sp_api::decl_runtime_apis! {
    pub trait Funds {
        fn balance(account: u32) -> u64;
        fn reset();
    }

    pub trait Builder {
        fn build(block: Block) -> Block;
    }
}

pub fn check<Block: BlockT, Api: Funds<Block>>(
    api: &Api,
    at: Block::Hash,
    account: u32,
) -> Result<u64, ApiError> {
    api.balance(at, account)
}
