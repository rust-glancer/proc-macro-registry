#[derive(typst_bake_macros::IntoValue)]
pub struct Caption<T> {
    pub text: T,
}

#[derive(typst_bake_macros::IntoDict)]
pub struct Settings {
    pub attempts: i64,
}
