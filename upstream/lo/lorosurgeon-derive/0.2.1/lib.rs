#[derive(lorosurgeon::Hydrate, lorosurgeon::Reconcile)]
#[loro(root = "points")]
pub struct Point {
    #[key]
    pub id: i64,
    #[loro(rename = "x-pos")]
    pub x: i64,
    pub label: Option<String>,
}
