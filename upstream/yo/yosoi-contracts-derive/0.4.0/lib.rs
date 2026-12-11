use yosoi::LocateOutcome;
use yosoi::contracts::{Contract, ContractSchema, ContractSchemaError};

#[derive(yosoi::prelude::Contract)]
#[ys(id = "listing", description = "One listing")]
pub struct Listing {
    #[ys(description = "Its title")]
    pub title: String,
    #[ys(description = "Its subtitle")]
    pub subtitle: Option<String>,
}

pub fn schema() -> Result<&'static ContractSchema, ContractSchemaError> {
    Listing::schema()
}

pub fn inspect_candidate(found: &LocateOutcome) {
    let extracted = Listing::extract(found);
    let candidates: &[<Listing as Contract>::Candidate] = extracted.candidates();
    if let Some(candidate) = candidates.first() {
        let _ = &candidate.subtitle;
    }
}
