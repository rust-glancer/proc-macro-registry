use parquet_derive::{ParquetRecordReader, ParquetRecordWriter};

#[derive(ParquetRecordReader, ParquetRecordWriter)]
pub struct Record {
    pub enabled: bool,
    pub index: i64,
}

pub fn schema(
    records: &[Record],
) -> Result<parquet::schema::types::TypePtr, parquet::errors::ParquetError> {
    parquet::record::RecordWriter::schema(&records)
}
