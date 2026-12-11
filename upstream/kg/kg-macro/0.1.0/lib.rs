use facet::Facet;
use kg_macro::{kg_mapping_delim, kg_schema};

pub const DELIMITER: &str = kg_mapping_delim!();

#[kg_schema]
pub struct Input {
    #[kg_mapping(kiro_schema_path = "Schema.id", description = "Identifier")]
    pub id: String,
    name: String,
}
