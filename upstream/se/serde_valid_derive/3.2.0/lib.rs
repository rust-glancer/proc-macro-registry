use serde_valid::{validation::Error, Validate as ValidateRecord};

fn even(value: &u8) -> Result<(), Error> {
    if value % 2 == 0 {
        Ok(())
    } else {
        Err(Error::Custom("must be even".into()))
    }
}

#[derive(ValidateRecord)]
pub struct Reading {
    #[validate(minimum = 1)]
    pub count: u8,
    #[validate(custom = even)]
    pub value: u8,
}

#[derive(ValidateRecord)]
pub struct Batch {
    #[validate]
    pub reading: Reading,
}

#[test]
fn the_facade_alias_validates_fields_and_nested_values() {
    assert!(Batch {
        reading: Reading { count: 1, value: 2 }
    }
    .validate()
    .is_ok());
    assert!(Batch {
        reading: Reading { count: 0, value: 3 }
    }
    .validate()
    .is_err());
}
