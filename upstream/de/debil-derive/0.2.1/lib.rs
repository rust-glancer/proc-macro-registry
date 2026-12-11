use debil::{
    Accessor, FieldAttribute, SqlMapper as SQLMapper, SqlTable as SQLTable, SqlValue as SQLValue,
    Table,
};

#[derive(Clone)]
pub struct SqlInteger(i32);

impl SQLValue<i32> for SqlInteger {
    fn column_type(_: std::marker::PhantomData<i32>, _: i32) -> String {
        "integer".into()
    }

    fn serialize(value: i32) -> Self {
        Self(value)
    }

    fn deserialize(self) -> i32 {
        self.0
    }
}

#[derive(Table, Accessor)]
#[sql(table_name = "records", sql_type = "SqlInteger", primary_key = "id")]
pub struct Row {
    pub id: i32,
}

pub fn columns() -> (&'static str, Vec<(String, String, FieldAttribute)>) {
    (Row::id(), debil::schema_of::<Row>())
}
