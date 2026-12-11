use extendr_api::prelude::*;

#[extendr(r_name = "emit", mod_name = "native_emit", use_rng = true, invisible)]
pub fn emit(value: u32) -> u32 {
    value
}

#[derive(TryFromList, IntoList, IntoDataFrameRow)]
pub struct Entry {
    pub name: String,
    #[into_list(ignore)]
    pub cache: i32,
}

#[allow(deprecated)]
#[derive(IntoRobj)]
pub struct Legacy {
    pub name: String,
}

pub fn values(weight: u32, label: &str) {
    let _ = list!(weight = weight, label);
    let _ = pairlist!(weight = weight, label = label);
    let _ = call!("sum", value = weight);
    let _ = R!("1 + 2");
    let _ = Rraw!("NULL");
}

#[extendr]
pub fn count() -> i32 {
    1
}

extendr_module! {
    mod report;
    fn count;
}

pub fn metadata_entry() -> fn() -> extendr_api::metadata::Metadata {
    get_report_metadata
}
