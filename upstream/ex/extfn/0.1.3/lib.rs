#[extfn::extfn]
pub fn prefix(self: &String, count: usize) -> &str {
    &self[..count]
}

#[extfn::extfn]
fn reset(self: &mut Vec<u8>) {
    self.clear();
}

#[extfn::extfn]
pub async fn length(self: &String) -> usize {
    self.len()
}
