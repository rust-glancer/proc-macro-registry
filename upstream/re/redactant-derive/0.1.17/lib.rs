use redactant::Redact;

#[derive(Redact)]
#[redact(default = "redact")]
pub struct Account {
    #[redact(keep)]
    pub id: u64,
    #[redact]
    pub token: String,
    #[redact(fingerprint)]
    pub diagnostic: Vec<u8>,
}
