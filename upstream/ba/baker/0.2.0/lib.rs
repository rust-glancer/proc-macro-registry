use baker::Bake;

#[derive(Bake)]
/// Settings before baking.
#[baked(name = "Config", name_view = "BorrowedConfig")]
pub struct Raw {
    pub id: u32,
}
