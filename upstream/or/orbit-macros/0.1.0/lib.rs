use orbit_orm::OrbitModel;

#[derive(OrbitModel)]
#[orbit(table = "entries")]
pub struct Entry {
    pub id: i32,
    #[orbit(fillable, column = "display_name")]
    pub label: String,
}
