use microtemplate::{Context, Substitutions};

#[derive(Substitutions)]
pub struct Replacements<'a> {
    pub heading: &'a str,
    pub keyword: &'a str,
}

pub fn lookup<'a>(context: &'a Replacements<'_>, field: &str) -> &'a str {
    context.get_field(field)
}
