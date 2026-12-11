#[extend::ext(name = CountExt, supertraits = Clone + Default)]
pub impl String {
    const LIMIT: usize = 3;

    fn count_chars(&self) -> usize {
        self.chars().count()
    }
}

#[extend::ext_sized]
impl u32 {
    fn increase(self) -> u32 {
        self + 1
    }
}

pub fn exercise(value: String) -> usize {
    value.count_chars() + 2_u32.increase() as usize
}
