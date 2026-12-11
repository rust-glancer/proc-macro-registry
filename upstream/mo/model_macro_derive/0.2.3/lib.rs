use model_macro_derive::{Model, ModelValidate};
use std::{any::Any, error::Error, fmt};

#[derive(Debug)]
struct ResponseError {
    biz_res: String,
    message: Option<String>,
}

impl fmt::Display for ResponseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} {}",
            self.biz_res,
            self.message.as_deref().unwrap_or("")
        )
    }
}

impl Error for ResponseError {}

pub trait ModelTrait {
    fn clear_model(&self) -> Self;
    fn new() -> Self;
    fn clone_model(&self) -> Self;
    fn set_field(
        &mut self,
        value: String,
        name: &str,
    ) -> Result<&Self, Box<dyn Error + Send + Sync>>;
    fn get_field_str(&self, name: &str) -> Option<String>;
}

pub trait Validator {
    fn checkout(&self) -> Result<usize, Box<dyn Error + Send + Sync>>;
}

#[derive(Clone, Default, Model, ModelValidate)]
pub struct Filter {
    retries: u32,
}

impl Filter {
    fn get_field_mut<T: 'static>(&mut self, _: &str) -> Option<&mut T> {
        (&mut self.retries as &mut dyn Any).downcast_mut()
    }

    fn validate(&self) -> Result<(), &'static str> {
        Ok(())
    }
}
