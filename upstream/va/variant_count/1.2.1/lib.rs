use variant_count::VariantCount;

#[derive(VariantCount)]
pub enum Event<T>
where
    T: Copy,
{
    Ready,
    Message(T),
    Data { message: T },
}

#[derive(VariantCount)]
enum Empty {}

pub const COUNT: (usize, usize) = (Event::<u8>::VARIANT_COUNT, Empty::VARIANT_COUNT);
