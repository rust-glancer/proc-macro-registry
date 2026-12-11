#[derive(getters3::Getters)]
#[getters(mutable, clone)]
pub struct Entry {
    pub label: String,
    #[getters(skip_clone, deref)]
    pub size: usize,
}

#[derive(getters3::Getters)]
pub struct Pair<T>(T, usize);

pub fn pair_values(pair: &Pair<String>) -> (&String, &usize) {
    (pair.first_ref(), pair.last_ref())
}
