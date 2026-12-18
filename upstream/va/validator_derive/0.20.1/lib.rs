use validator::{Validate as Check, ValidateArgs, ValidationError, ValidationErrors};

pub const MIN: u64 = 3;

pub fn check_user(_: &str) -> Result<(), ValidationError> {
    Ok(())
}

pub fn check_signup(_: &Signup) -> Result<(), ValidationError> {
    Ok(())
}

#[derive(Check)]
#[validate(schema(function = check_signup, skip_on_field_errors = false))]
pub struct Signup {
    #[validate(length(min = MIN), custom(function = "crate::check_user"))]
    pub user: String,
    pub password: String,
    #[validate(must_match(other = "password"))]
    pub repeat: String,
}

pub struct Context {
    pub visits: usize,
}

pub fn check_form(_: &str, context: &mut Context) -> Result<(), ValidationError> {
    context.visits += 1;
    Ok(())
}

#[derive(validator::Validate)]
#[validate(context = Context, mutable)]
pub struct Form {
    #[validate(custom(function = "crate::check_form", use_context))]
    pub email: String,
}

pub fn simple(signup: &Signup) -> Result<(), ValidationErrors> {
    signup.validate()
}

pub fn with_context(form: &Form, context: &mut Context) -> Result<(), ValidationErrors> {
    form.validate_with_args(context)
}

#[derive(Check)]
#[validate(context = Context)]
pub struct Config<'a, T: Clone, U> {
    pub values: (&'a T, U),
}

pub fn validate_config<T: Clone, U>(
    config: &Config<'_, T, U>,
    context: &Context,
) -> Result<(), ValidationErrors> {
    config.validate_with_args(context)
}

#[derive(Check)]
#[validate(context = Context)]
pub struct Contact<'a, const N: usize, T: Copy = u8>
where
    T: Send,
{
    #[validate(required, email)]
    pub email: Option<String>,
    pub values: &'a [T; N],
}

pub fn validate_contact(
    contact: &Contact<'_, 3>,
    context: &Context,
) -> Result<(), ValidationErrors> {
    contact.validate_with_args(context)
}
