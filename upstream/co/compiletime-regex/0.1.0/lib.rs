pub fn valid_identifier(input: &str) -> bool {
    compiletime_regex::regex!(r"^[a-z]+$").is_match(input)
}
