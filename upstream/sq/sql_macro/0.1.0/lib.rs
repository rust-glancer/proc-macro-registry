extern crate self as neon_wasi_http;

pub mod orm {
    use serde_json::Value;

    pub trait NeonTable {
        fn table_name() -> &'static str;
        fn pk_column_name() -> &'static str;
        fn on_conflict_sql() -> &'static str;
        fn pk_value(&self) -> Value;
        fn to_sql_insert_transaction(&self) -> (String, Vec<Value>);
        fn to_sql_update(&self) -> (String, Vec<Value>);
        fn to_sql_delete(&self) -> (String, Vec<Value>);
        fn select_as_json_sql() -> String;
        fn simple_column_names() -> Vec<&'static str>;
        fn to_sql_parts(
            &self,
            parent_cte_name: &str,
            parent_table_name: &str,
            param_offset: usize,
        ) -> (Vec<String>, Vec<Value>);
    }
}

#[derive(sql_macro::NeonTable, serde::Serialize)]
#[neon_table(table_name = "users", pk = "row_id")]
pub struct Account {
    pub row_id: u64,
    pub display: String,
}
