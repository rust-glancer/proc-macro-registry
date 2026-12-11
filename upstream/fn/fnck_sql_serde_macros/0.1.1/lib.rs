use fnck_sql_serde_macros::ReferenceSerialization;
use serdes::ReferenceSerialization as _;

mod errors {
    pub type DatabaseError = std::io::Error;
}

mod storage {
    pub trait Transaction {}
    pub struct TableCache;
}

mod serdes {
    use crate::errors::DatabaseError;
    use crate::storage::{TableCache, Transaction};
    use std::io::{Read, Write};

    pub struct ReferenceTables;

    pub trait ReferenceSerialization: Sized {
        fn encode<W: Write>(
            &self,
            writer: &mut W,
            direct: bool,
            tables: &mut ReferenceTables,
        ) -> Result<(), DatabaseError>;

        fn decode<T: Transaction, R: Read>(
            reader: &mut R,
            drive: Option<(&T, &TableCache)>,
            tables: &ReferenceTables,
        ) -> Result<Self, DatabaseError>;
    }

    impl ReferenceSerialization for u8 {
        fn encode<W: Write>(
            &self,
            writer: &mut W,
            _: bool,
            _: &mut ReferenceTables,
        ) -> Result<(), DatabaseError> {
            writer.write_all(&[*self])
        }

        fn decode<T: Transaction, R: Read>(
            reader: &mut R,
            _: Option<(&T, &TableCache)>,
            _: &ReferenceTables,
        ) -> Result<Self, DatabaseError> {
            let mut bytes = [0];
            reader.read_exact(&mut bytes)?;
            Ok(bytes[0])
        }
    }
}

#[derive(ReferenceSerialization)]
pub struct Pair {
    pub left: u8,
    pub right: u8,
}

#[derive(ReferenceSerialization)]
pub struct TuplePair(pub u8, pub u8);
