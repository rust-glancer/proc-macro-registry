pub type Replacement = String;

typify::import_types!(
    schema = "parcel.json",
    replace = { External = crate::Replacement },
    struct_builder = true,
);

pub fn parcel(data: Replacement) -> Result<Parcel, impl std::error::Error> {
    Parcel::builder().data(data).try_into()
}
