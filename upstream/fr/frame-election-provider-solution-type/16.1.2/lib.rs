use frame_election_provider_support::{generate_solution_type, NposSolution};
use frame_support::traits::ConstU32;
use sp_arithmetic::Perbill;

generate_solution_type!(
    pub struct Election::<
        VoterIndex = u16,
        TargetIndex = u8,
        Accuracy = Perbill,
        MaxVoters = ConstU32::<128>,
    >(4)
);

pub const LIMIT: usize = Election::LIMIT;
