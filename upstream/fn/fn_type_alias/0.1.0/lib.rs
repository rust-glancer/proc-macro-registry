use fn_type_alias::type_alias;

#[type_alias(Identity)]
pub fn identity<T>(item: T) -> T {
    item
}

#[type_alias(pub(crate), Callback)]
pub unsafe extern "C" fn callback(value: u32) -> u32 {
    value
}

pub fn exercise() -> u32 {
    let pointer: Identity<u32> = identity;
    let _: Callback = callback;
    pointer(9)
}

#[type_alias(Combine)]
pub fn combine<T: Copy, U>(left: T, right: U) -> (T, U)
where
    U: Clone,
{
    (left, right)
}
