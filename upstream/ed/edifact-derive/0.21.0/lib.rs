use edifact::{
    EdifactCompositeDeserialize, EdifactCompositeSerialize, EdifactDeserialize, EdifactSerialize,
};

#[derive(EdifactCompositeDeserialize, EdifactCompositeSerialize)]
pub struct Components {
    pub identifier: String,
    pub status: Option<String>,
}

#[derive(EdifactDeserialize, EdifactSerialize)]
#[edifact(segment = "BGM")]
pub struct Header {
    #[edifact(element = 0)]
    pub number: String,
    #[edifact(element = 2)]
    pub status: Option<String>,
}

pub fn check(header: &Header) -> Result<String, edifact::EdifactError> {
    edifact::to_edifact_string(header)
}
