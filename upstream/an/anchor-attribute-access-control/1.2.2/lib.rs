use anchor_lang::access_control;

fn allowed(authorized: bool) -> anchor_lang::Result<()> {
    if authorized {
        Ok(())
    } else {
        Err(anchor_lang::error::ErrorCode::AccountNotSigner.into())
    }
}

fn active(active: bool) -> anchor_lang::Result<()> {
    allowed(active)
}

#[access_control(allowed(authorized), active(enabled))]
pub fn update(authorized: bool, enabled: bool) -> anchor_lang::Result<u64> {
    Ok(42)
}
