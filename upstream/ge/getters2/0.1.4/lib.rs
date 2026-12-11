use getters2::Getters;

#[derive(Getters)]
#[getters(mutable, clone)]
pub struct Item {
    #[getters(skip)]
    name: String,
    #[getters(deref, skip_clone, skip_mutable)]
    count: u32,
}

#[derive(Getters)]
#[getters(mutable)]
pub struct Pair(u8, String);

pub fn update(value: &mut Item, pair: &mut Pair) -> (String, u32) {
    value.name_mut().push('!');
    pair.last_mut().push('!');
    (value.name_clone(), value.count_deref())
}
