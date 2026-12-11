use include_oracle_sql_args::map;

pub fn scalar(arg: u64) -> u64 {
    map!(arg => "SELECT " :arg " WHERE x = " :arg)
}

pub fn list(items: &[u32]) -> &[u32] {
    map!(items => "WHERE x IN (" #items ")")
}
