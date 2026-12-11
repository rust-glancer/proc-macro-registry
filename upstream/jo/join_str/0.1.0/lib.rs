pub fn welcome(name: &str) -> String {
    join_str::jstr!(r#"Welcome, {name}!"#)
}
