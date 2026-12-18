use turso_ext::{
    register_extension, scalar, AggFunc, AggregateDerive, ScalarDerive, ScalarFunc, Value,
};
use turso_macros::{turso_assert, turso_assert_eq, AtomicEnum, Description};

#[derive(Description, AtomicEnum)]
pub enum State {
    #[desc = "Busy"]
    Busy,
    Idle,
}

pub fn description(state: State) -> Option<String> {
    AtomicState::new(state)
        .get()
        .get_description()
        .map(str::to_owned)
}

#[scalar(name = "count_values", alias = "count_args")]
fn count_values(args: &[Value]) -> Value {
    Value::from_integer(args.len() as i64)
}

#[derive(ScalarDerive)]
pub struct Constant;

impl ScalarFunc for Constant {
    type State = i64;
    const NAME: &'static str = "constant";

    fn init() -> Self::State {
        4
    }

    fn call(state: &Self::State, _: &[Value]) -> Value {
        Value::from_integer(*state)
    }
}

#[derive(AggregateDerive)]
pub struct Total;

impl AggFunc for Total {
    type State = i64;
    type Error = &'static str;
    const NAME: &'static str = "total";
    const ARGS: i32 = 1;

    fn step(state: &mut Self::State, args: &[Value]) {
        *state += args.len() as i64;
    }

    fn finalize(state: Self::State) -> Result<Value, Self::Error> {
        Ok(Value::from_integer(state))
    }
}

register_extension! { scalars: { count_values, Constant }, aggregates: { Total } }

pub fn check_row_count(count: u32) {
    turso_assert!(count > 0);
    turso_assert_eq!(count, 1);
}

#[allow(unexpected_cfgs)]
#[turso_macros::allocation_site(witness_site)]
pub fn allocation_bearing_function(witness_site: u8) -> u8 {
    witness_site
}
