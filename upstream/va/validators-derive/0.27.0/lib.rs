use std::sync::LazyLock;

use validators::prelude::{
    ValidateBoolean, ValidateLength, ValidateNumber, ValidateString, Validator, validators_prelude,
};
use validators::regex::Regex;

#[derive(Validator)]
#[validator(semver)]
pub struct Version(validators::semver::Version);

#[derive(Validator)]
#[validator(length(min = 1, max = 3))]
pub struct Short(Vec<u8>);

static PATTERN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[a-z]+$").expect("fixed pattern"));

#[derive(Validator)]
#[validator(regex(regex(PATTERN)))]
pub struct Matching(String);

#[derive(Validator)]
#[validator(boolean)]
pub struct Toggle(bool);

#[derive(Validator)]
#[validator(number)]
pub struct Amount(f64);

pub fn accepts_examples() -> bool {
    Version::parse_str("1.2.3").is_ok()
        && Short::validate_collection(&vec![1]).is_ok()
        && Matching::validate_str("abc").is_ok()
        && Toggle::parse_bool(true).is_ok()
        && Amount::parse_f64(2.0).is_ok()
}
