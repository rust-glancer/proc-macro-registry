use scale_info as metadata;
use scale_info::TypeInfo as Describe;

#[derive(Describe)]
#[scale_info(crate = metadata, capture_docs = "never", replace_segment("old", "new"))]
pub struct Value {
    #[codec(compact)]
    pub number: u64,
    #[codec(skip)]
    pub cache: bool,
}

#[derive(Describe)]
#[scale_info(bounds(T: Describe))]
pub struct Generic<T>(pub T);

#[test]
fn callers_can_use_generated_metadata() {
    fn with_info<T: scale_info::TypeInfo<Identity = T>>() {
        let _: scale_info::Type = T::type_info();
    }

    with_info::<Value>();
    with_info::<Generic<u32>>();
}

#[derive(Describe)]
#[scale_info(bounds(T: Describe))]
pub struct Bounded<T>(pub T)
where
    T: Copy;

fn requires_metadata<T: Describe>() {}
const _: fn() = requires_metadata::<Bounded<u32>>;

#[derive(Describe)]
#[scale_info(bounds(T: Describe, U: Describe + Clone,))]
pub struct Pair<T: Clone, U = u16>(pub T, pub U)
where
    T: Copy;

#[derive(Describe)]
#[scale_info(crate = metadata)]
pub enum Choice<T, S> {
    Ok(T),
    Error(S),
    Empty,
}

const _: fn() = requires_metadata::<Pair<u8>>;
const _: fn() = requires_metadata::<Choice<u8, u16>>;
