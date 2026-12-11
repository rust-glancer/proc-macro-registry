use add_getters_setters::{AddGetter, AddGetterMut, AddGetterVal, AddSetter};

#[derive(AddGetter, AddGetterMut, AddGetterVal, AddSetter)]
#[get]
#[set]
pub struct Sample<T: Copy> {
    #[get]
    #[get_mut]
    #[get_val]
    size: T,
    other: u8,
}

pub fn use_methods<T: Copy>(value: &mut Sample<T>, replacement: T) -> T {
    let _: &u8 = value.get_other();
    let _: &T = value.get_size();
    let _: &mut T = value.get_size_mut();
    value.set_size(replacement);
    value.set_other(3);
    value.size()
}
