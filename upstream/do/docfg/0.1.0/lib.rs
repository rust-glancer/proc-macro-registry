#[docfg::docfg(unix)]
pub struct UnixOnly;

#[docfg::docfg(not(test))]
pub fn production() {}
