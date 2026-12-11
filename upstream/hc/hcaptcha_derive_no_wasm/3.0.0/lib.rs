use hcaptcha_no_wasm::Hcaptcha;

#[derive(hcaptcha_derive_no_wasm::Hcaptcha)]
pub struct Submission {
    #[captcha]
    pub token: String,
}

pub fn verify_type<T: Hcaptcha>(_: &T) {}
