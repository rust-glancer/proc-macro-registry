use rialo_sol_attribute_access_control::access_control;

fn valid(_: u8) -> Result<(), &'static str> {
    Ok(())
}

struct Policy;

impl Policy {
    fn prepare(_: &u8) -> Result<(), &'static str> {
        Ok(())
    }
}

#[access_control(Policy::prepare(&value) valid(value))]
pub fn apply(value: u8) -> Result<u8, &'static str> {
    Ok(value)
}

#[access_control(valid(value))]
pub async fn apply_async(value: u8) -> Result<u8, &'static str> {
    Ok(value)
}
