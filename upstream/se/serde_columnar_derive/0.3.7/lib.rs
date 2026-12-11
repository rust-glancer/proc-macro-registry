use serde_columnar::{columnar, ColumnarError, FieldAnalyze};

#[columnar(vec, map, ser, de, iterable)]
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub count: u32,
    #[columnar(strategy = "BoolRle")]
    pub present: bool,
}

#[columnar(ser, de)]
#[derive(Debug, FieldAnalyze, PartialEq)]
pub struct Table {
    #[analyze]
    #[columnar(class = "vec", iter = "Row")]
    pub rows: Vec<Row>,
}

pub fn exercise() -> Result<(), ColumnarError> {
    let table = Table {
        rows: vec![Row {
            count: 3,
            present: true,
        }],
    };

    let bytes = serde_columnar::to_vec(&table)?;
    assert_eq!(serde_columnar::from_bytes::<Table>(&bytes)?, table);
    let decoded = serde_columnar::iter_from_bytes::<Table>(&bytes)?;
    assert_eq!(decoded.rows.collect::<Result<Vec<_>, _>>()?, table.rows);
    let _ = table.analyze();
    Ok(())
}
