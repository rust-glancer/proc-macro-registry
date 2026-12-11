use assert_struct::assert_struct;

#[derive(Debug)]
pub struct Account {
    pub id: u32,
    pub status: String,
}

pub fn check(account: Account, expected_id: u32, prefix: &str) {
    assert_struct!(
        account,
        Account {
            id: expected_id,
            ..
        }
    );
    assert_struct!(account, { status.starts_with(prefix): true });
}
