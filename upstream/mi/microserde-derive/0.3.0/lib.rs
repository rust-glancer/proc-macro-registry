//! A named record, an enum wire name, and a transparent generic newtype.

use microserde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Deserialize, Serialize)]
pub struct Record {
    #[serde(default)]
    pub count: u32,
    #[serde(rename = "status")]
    pub state: State,
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
pub enum State {
    #[serde(rename = "in-progress")]
    Active,
    Complete,
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(transparent)]
pub struct Payload<T>(pub Vec<T>);

#[test]
fn serialized_representation_matches_the_options() {
    let record: Record = microserde::json::from_str(r#"{"status":"in-progress"}"#).unwrap();
    assert_eq!(
        record,
        Record {
            count: 0,
            state: State::Active,
        }
    );
    assert_eq!(
        microserde::json::to_string(&record),
        r#"{"count":0,"status":"in-progress"}"#
    );
    let list = Payload(vec![3, 4]);
    assert_eq!(microserde::json::to_string(&list), "[3,4]");
    assert_eq!(
        microserde::json::from_str::<Payload<u32>>("[3,4]").unwrap(),
        list
    );
}
