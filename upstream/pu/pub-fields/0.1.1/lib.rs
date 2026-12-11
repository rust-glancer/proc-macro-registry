mod models {
    use pub_fields::pub_fields;

    #[pub_fields]
    #[derive(Debug)]
    pub struct Record<T = u8>
    where
        T: Copy,
    {
        #[doc = "visible"]
        value: T,
        pub(crate) private: u32,
        pub ready: bool,
    }

    #[pub_fields]
    pub struct Payload<T = u32>(T, pub(crate) bool);

    #[pub_fields]
    pub struct Borrowed<'a, T>(&'a T, pub(crate) bool);

    #[pub_fields]
    pub struct Marker;
}

pub use models::{Borrowed, Marker, Payload, Record};

pub fn get(record: Record, payload: Payload) -> (u8, u32) {
    (record.value, payload.0)
}

pub fn borrow<'a, T>(payload: Borrowed<'a, T>) -> &'a T {
    payload.0
}
