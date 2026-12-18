fn check_name(name: &str) -> Result<(), valid8r::ValidationError> {
    if name.is_empty() {
        Err(valid8r::ValidationError::new("empty"))
    } else {
        Ok(())
    }
}

#[derive(valid8r::Validate)]
pub struct User {
    #[validate(custom(function = check_name))]
    pub name: String,
}

pub struct Policy;

#[derive(valid8r::Validate)]
#[validate(mutable = true, context = crate::Policy)]
pub struct Account {
    pub name: String,
}
