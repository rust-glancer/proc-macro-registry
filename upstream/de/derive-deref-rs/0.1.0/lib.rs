use derive_deref_rs::Deref;

#[derive(Deref)]
pub struct Tuple<T>(T);

#[derive(Deref)]
pub struct Data<'a> {
    pub id: u64,
    #[deref]
    inner: &'a mut Vec<String>,
}

pub fn append(mut data: Data<'_>, value: Tuple<String>) {
    data.push(value.to_string());
}
