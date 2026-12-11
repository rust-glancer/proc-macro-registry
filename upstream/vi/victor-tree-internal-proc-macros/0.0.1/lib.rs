pub mod fonts {
    pub struct FontError;
    pub struct Tag(pub [u8; 4]);

    pub trait SfntTable {
        const TAG: Tag;
    }

    pub mod parsing {
        use super::FontError;
        use std::convert::TryInto;
        use std::marker::PhantomData;

        pub trait ReadFromBytes: Sized {
            fn read_from(bytes: &[u8]) -> Result<Self, FontError>;
        }

        impl ReadFromBytes for u16 {
            fn read_from(bytes: &[u8]) -> Result<Self, FontError> {
                bytes
                    .try_into()
                    .map(u16::from_be_bytes)
                    .map_err(|_| FontError)
            }
        }

        pub struct Position<T>(PhantomData<T>);

        impl<T> Position<T> {
            pub fn offset_bytes<U>(self, _: u32) -> Position<U> {
                Position(PhantomData)
            }
        }
    }

    #[derive(victor_tree_internal_proc_macros::SfntTable)]
    #[repr(C)]
    #[tag = "head"]
    pub struct Header {
        pub flags: u16,
        pub version: u16,
    }

    #[derive(victor_tree_internal_proc_macros::ReadFromBytes)]
    pub struct Offset(pub u16);
}
