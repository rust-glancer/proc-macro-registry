#[derive(derive_variants::EnumVariants)]
#[variant_derive(Clone, Debug)]
#[variant_attr(repr(u8))]
pub enum Event {
    None,
    Payload(u16),
    Named { name: String },
}
