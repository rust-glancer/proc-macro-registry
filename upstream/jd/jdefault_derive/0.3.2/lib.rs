use jdefault_derive::Jdefault;

#[derive(Jdefault)]
pub struct Configuration {
    pub enabled: bool,
    #[jd(default = 3)]
    pub count: u16,
}

#[derive(Jdefault)]
pub enum Policy {
    Strict,
    #[jd(enum_default)]
    Relaxed,
}

#[derive(Jdefault)]
pub struct Count(pub u8, pub bool);

pub fn defaults() -> (Configuration, Policy, Count) {
    (
        Configuration::default(),
        Policy::default(),
        Count::default(),
    )
}

#[derive(Jdefault)]
pub enum RetryingPolicy {
    Strict,
    #[jd(default)]
    Relaxed {
        attempts: u16,
    },
}

pub fn retrying_default() -> RetryingPolicy {
    RetryingPolicy::default()
}
