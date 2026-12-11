use documented::{
    Documented, DocumentedFields, DocumentedFieldsOpt, DocumentedOpt, DocumentedVariants,
    DocumentedVariantsOpt,
};

/// Calculation settings.
#[derive(Documented, DocumentedFields)]
pub struct Settings<T> {
    /// The supplied value.
    pub value: T,
}

#[derive(DocumentedOpt, DocumentedFieldsOpt)]
pub struct OptionalSettings {
    pub threshold: i32,
}

#[derive(DocumentedVariants)]
pub enum Readiness {
    /// The expected duration.
    Waiting(u32),
}

#[derive(DocumentedVariantsOpt)]
pub enum Outcome {
    Pending,
    /// A result was found.
    Found {
        value: i32,
    },
}

pub fn documented_values(
    readiness: &Readiness,
    outcome: &Outcome,
) -> (&'static str, Option<&'static str>) {
    (readiness.get_variant_docs(), outcome.get_variant_docs())
}

pub const SETTING_DOCS: &str = Settings::<i32>::DOCS;
pub const SETTING_FIELD_DOCS: &[&str] = Settings::<i32>::FIELD_DOCS;
pub const OPTIONAL_DOCS: Option<&str> = OptionalSettings::DOCS;
pub const OPTIONAL_FIELD_DOCS: &[Option<&str>] = OptionalSettings::FIELD_DOCS;

#[doc = "User help"]
#[documented::docs_const(rename = "HELP")]
pub fn help() {}

#[documented::docs_const(rename = "FALLBACK_HELP", default = HELP)]
pub fn fallback_help() {}
