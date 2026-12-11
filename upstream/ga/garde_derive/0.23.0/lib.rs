use garde::Validate;

pub struct Policy {
    pub maximum: usize,
}

#[derive(Validate)]
#[garde(context(Policy as limits))]
pub struct Profile {
    #[garde(custom(check_name), length(min = 1))]
    pub name: String,
}

fn check_name(name: &str, limits: &Policy) -> Result<(), garde::Error> {
    if name.len() <= limits.maximum {
        Ok(())
    } else {
        Err(garde::Error::new("name is too long"))
    }
}

pub fn validate(profile: &Profile, context: &Policy) -> Result<(), garde::Report> {
    profile.validate_with(context)
}

pub fn name_errors(report: &garde::Report) -> usize {
    garde::select!(report, name).count()
}

pub fn reported_name_count(report: &garde::Report) -> usize {
    garde::select!(report, [1][2].name).count()
}
