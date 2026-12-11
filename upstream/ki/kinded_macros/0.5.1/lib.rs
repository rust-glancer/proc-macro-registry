use kinded::Kinded;

#[derive(Kinded)]
#[kinded(kind = Category, derive(Hash))]
pub enum Value {
    #[kinded(rename = "text-value")]
    Text(String),
    Numeric(u32),
    Named {
        code: u8,
    },
}

pub fn category(value: &Value) -> (Category, &'static str) {
    let category = Category::from(value);
    (category, category.as_str())
}
