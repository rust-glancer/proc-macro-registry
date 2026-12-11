use hdk_proc_macros::zome;

#[zome]
mod api {
    use hdk::prelude::*;
    use serde_derive::{Deserialize, Serialize};

    #[init]
    fn setup() -> Result<(), String> {
        Ok(())
    }

    #[validate_agent]
    fn verify(_agent: EntryValidationData<AgentId>) -> Result<(), String> {
        Ok(())
    }

    #[zome_fn("hc_public")]
    fn greet(value: String) -> JsonString {
        JsonString::from_json(&value)
    }
}

pub fn list_zome_functions() -> hdk::holochain_core_types::dna::zome::ZomeFnDeclarations {
    __list_functions()
}
