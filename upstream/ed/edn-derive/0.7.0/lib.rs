//! Struct field names and enum variants become EDN keywords.

use edn_derive::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub enum PlanType {
    Free,
    AnnualPlan,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub account_id: u32,
    pub plan: PlanType,
}

#[test]
fn keywords_round_trip_through_edn() {
    let record = Record {
        account_id: 17,
        plan: PlanType::AnnualPlan,
    };
    let encoded = edn_rs::to_string(&record);
    assert_eq!(encoded, "{ :account-id 17, :plan :plan-type/annual-plan, }");
    let decoded: Record = edn_rs::from_str(&encoded).unwrap();
    assert_eq!(decoded, record);
}
