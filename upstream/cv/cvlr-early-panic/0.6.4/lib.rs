use cvlr_early_panic::early_panic;

fn fetch(value: u32) -> Result<u32, &'static str> {
    if value == 0 {
        Err("zero")
    } else {
        Ok(value)
    }
}

#[early_panic]
pub fn handle(value: u32) -> Result<u32, &'static str> {
    let count = fetch(value)?;
    Ok(count)
}

#[early_panic]
pub fn conditional(failed: bool) -> Result<u32, &'static str> {
    if failed {
        return Err("early failure");
    }
    Ok(4)
}
