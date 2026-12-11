use derive_trait::derive_trait;

pub struct Wrapper<T>(pub T);

#[derive_trait(pub Read: Sized)]
impl<T> Wrapper<T>
where
    T: Copy + Into<u16>,
{
    pub fn value(&self) -> u16 {
        self.0.into()
    }

    fn offset(value: u16, increment: u16) -> u16 {
        value + increment
    }
}

pub fn read_with_offset<T: Read>(value: &T) -> u16 {
    T::offset(value.value(), 3)
}

struct Counter(u32);

#[derive_trait(Measure)]
impl Counter {
    #[doc = "Measure a weighted count."]
    fn weighted(&self, weight: u32) -> u32 {
        self.0 * weight
    }
}

pub fn weighted_count(count: u32, weight: u32) -> u32 {
    <Counter as Measure>::weighted(&Counter(count), weight)
}
