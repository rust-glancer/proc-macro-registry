pub const CHECKED: &str = surql_macros::surql_check!("SELECT * FROM user");
pub const QUERY: &str = surql_macros::surql_query!("SELECT * FROM user WHERE age > $min", min: u64);

#[surql_macros::surql_function("fn::get_entity")]
pub fn get_entity() {}
