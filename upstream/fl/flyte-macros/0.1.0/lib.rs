use flyte::FlyteStruct;
use serde::{Deserialize, Serialize};

#[derive(FlyteStruct, Serialize, Deserialize)]
pub struct Envelope {
    pub value: i64,
}

#[flyte::trace(version = "v2")]
async fn increment(input: Envelope) -> Result<Envelope, flyte::Error> {
    Ok(Envelope {
        value: input.value + 1,
    })
}

#[flyte::main]
#[flyte::task]
async fn process(input: Envelope) -> Result<Envelope, flyte::Error> {
    increment(input).await
}
