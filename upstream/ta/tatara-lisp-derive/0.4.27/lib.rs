use tatara_lisp::{DeriveKeywordSexp, DeriveTataraDomain};

#[derive(DeriveKeywordSexp)]
pub enum Role {
    Lead,
    Member,
}

#[derive(DeriveTataraDomain)]
#[tatara(keyword = "defgroup")]
pub struct Group {
    #[tatara(keyword_enum)]
    pub role: Role,
    pub title: String,
}

pub fn parse_role(input: &str) -> tatara_lisp::Result<Role> {
    <Role as tatara_lisp::domain::KeywordSexp>::from_keyword(input)
}
