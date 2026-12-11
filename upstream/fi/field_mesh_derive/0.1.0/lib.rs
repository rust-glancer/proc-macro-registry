#[derive(field_core::FieldData)]
pub struct Cells {
    #[forward]
    pub temperature: Vec<f64>,
    #[reverse]
    #[zero]
    pub heat: Vec<f64>,
}
