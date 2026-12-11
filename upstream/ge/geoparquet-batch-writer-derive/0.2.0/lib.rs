use geoparquet_batch_writer::{GeoParquetRowData, GeoParquetRowStruct};

#[derive(GeoParquetRowData)]
pub struct Row {
    pub geom: geo_types::Point<f64>,
    #[geo(name = "title")]
    pub label: String,
}

#[derive(Clone, Default, GeoParquetRowStruct)]
pub struct Metadata {
    pub label: String,
}
