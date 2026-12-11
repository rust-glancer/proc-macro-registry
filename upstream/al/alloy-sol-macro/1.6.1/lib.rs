use alloy_sol_types::{SolType, sol, sol_data};

type DefaultUint = sol!(uint);
type Signed = sol!(int104);
type FixedBytes = sol!(bytes32);
type FixedAddresses = sol!(address[3]);
type DynamicValues = sol!(uint256[]);

sol! {
    struct Balance {
        uint256 amount;
        uint256 reserved;
    }
}

trait Same<Rhs> {}
impl<T> Same<T> for T {}

fn equal_types<A: Same<B>, B>() {}

pub fn types() {
    equal_types::<DefaultUint, sol_data::Uint<256>>();
    equal_types::<Signed, sol_data::Int<104>>();
    equal_types::<FixedBytes, sol_data::FixedBytes<32>>();
    equal_types::<FixedAddresses, sol_data::FixedArray<sol_data::Address, 3>>();
    equal_types::<DynamicValues, sol_data::Array<sol_data::Uint<256>>>();
}

pub fn total(balance: Balance) -> <DefaultUint as SolType>::RustType {
    balance.amount + balance.reserved
}

sol! {
    enum Side {
        Buy,
        Sell,
    }
}

const _: usize = <Side as alloy_sol_types::SolEnum>::COUNT;

pub fn round_trip_side(side: Side) -> alloy_sol_types::Result<Side> {
    Side::try_from(u8::from(side))
}
