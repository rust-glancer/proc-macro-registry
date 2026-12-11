use reborrow_generic::Reborrow;

#[derive(reborrow_generic_derive::Reborrow)]
#[reborrow(ref)]
pub struct Holder<T: Copy>(T);

pub fn borrow<T: Copy>(holder: &mut Holder<T>) -> &mut Holder<T> {
    holder.rb()
}
