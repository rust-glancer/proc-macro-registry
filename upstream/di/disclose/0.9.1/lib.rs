use disclose::disclose;

#[disclose]
struct Bag {
    width: u8,
    pub(crate) label: String,
}

mod container {
    #[disclose::disclose(in crate::container)]
    struct Inner(u8, pub(super) bool);
}

pub fn width(bag: Bag) -> u8 {
    bag.width
}
