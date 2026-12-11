pub mod counter {
    use sylvia::ctx::{ExecCtx, InstantiateCtx, QueryCtx};
    use sylvia::cw_std::{Response, StdResult};
    use sylvia::{contract, entry_points};

    pub struct Counter;

    #[entry_points]
    #[contract]
    impl Counter {
        pub const fn new() -> Self {
            Self
        }

        #[sv::msg(instantiate)]
        fn initialize(&self, _ctx: InstantiateCtx, initial: u32) -> StdResult<Response> {
            Ok(Response::new().add_attribute("initial", initial.to_string()))
        }

        #[sv::msg(exec)]
        fn increment(&self, _ctx: ExecCtx, by: u32) -> StdResult<Response> {
            Ok(Response::new().add_attribute("by", by.to_string()))
        }

        #[sv::msg(query)]
        fn count(&self, _ctx: QueryCtx) -> StdResult<u32> {
            Ok(0)
        }
    }
}

pub mod control {
    use sylvia::ctx::{ExecCtx, QueryCtx};
    use sylvia::cw_std::{Response, StdError};
    use sylvia::interface;

    #[interface]
    pub trait Control {
        type Error: From<StdError>;

        #[sv::msg(exec)]
        fn set(&self, ctx: ExecCtx, value: u32) -> Result<Response, Self::Error>;

        #[sv::msg(query)]
        fn get(&self, ctx: QueryCtx) -> Result<u32, Self::Error>;
    }
}

pub fn witness() -> (
    counter::sv::InstantiateMsg,
    counter::sv::ExecMsg,
    control::sv::QueryMsg,
) {
    (
        counter::sv::InstantiateMsg::new(2),
        counter::sv::ExecMsg::increment(4),
        control::sv::QueryMsg::get(),
    )
}
