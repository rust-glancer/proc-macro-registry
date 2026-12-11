use std::borrow::Cow;

use icu_provider::{yoke, zerofrom, KeyedDataMarker};

#[icu_provider::data_struct(
    Plain,
    Keyed = "demo/key@1",
    marker(
        Regional,
        "demo/region@1",
        fallback_by = "region",
        extension_key = "ca"
    )
)]
pub struct Data<'data> {
    pub message: Cow<'data, str>,
}

pub fn data_key() -> icu_provider::DataKey {
    Regional::KEY
}
