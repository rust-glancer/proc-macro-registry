#[derive(welds::WeldsModel)]
#[welds(table = "products")]
pub struct Product {
    #[welds(rename = "product_id", primary_key)]
    pub id: i64,
    pub label: Option<String>,
}
