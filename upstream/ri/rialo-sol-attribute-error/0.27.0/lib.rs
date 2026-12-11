#[rialo_sol_attribute_error::error_code]
pub enum Failure {
    #[msg("missing")]
    Missing,
    Unknown = 5,
}

pub fn failure() -> rialo_sol_lang::error::Error {
    rialo_sol_attribute_error::error!(Failure::Missing)
}
