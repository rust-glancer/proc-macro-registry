use buoyant_kernel_derive::{IntoStructData, ToSchema, TryFromStructData};
use delta_kernel::expressions::Scalar;
use delta_kernel::schema::{StructType, schema};

#[derive(ToSchema, IntoStructData, TryFromStructData)]
pub struct Record {
    #[field_id = 2]
    pub entry_id: i64,
    pub title: String,
}

pub fn convert(record: Record) -> delta_kernel::KernelResult<Record> {
    let scalar: Scalar = record.into();
    scalar.try_into()
}

pub fn define() -> StructType {
    schema! { not_null "id": LONG, nullable "description": STRING }
}
