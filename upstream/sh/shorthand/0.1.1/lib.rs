use shorthand::ShortHand;

#[derive(ShortHand)]
pub struct Record {
    count: u32,
    name: String,
    #[shorthand(disable(get))]
    note: Option<String>,
}

pub fn update(item: &mut Record) -> (&str, u32) {
    item.set_count(2).set_note(None);
    (item.name(), item.count())
}
