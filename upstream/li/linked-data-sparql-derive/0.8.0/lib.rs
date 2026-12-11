use linked_data_sparql::{Deserialize, Serialize, Sparql, SparqlFilter};

#[derive(Deserialize, Serialize, Sparql)]
#[ld(prefix("ex" = "http://example.org/"))]
pub struct Contact {
    #[ld("ex:name")]
    pub name: String,
}

#[derive(SparqlFilter)]
#[ld(prefix("ex" = "http://example.org/"))]
pub struct ContactFilter {
    #[ld("ex:name")]
    pub name: Option<String>,
}

#[derive(Deserialize, Serialize, Sparql)]
pub enum State {
    #[ld("https://example.org/ready")]
    Ready,
    #[ld("https://example.org/held")]
    Held,
}
