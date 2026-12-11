use better_default::Default as BetterDefault;

#[derive(BetterDefault)]
pub struct Retry {
    #[default(5)]
    pub limit: u32,
    pub enabled: bool,
}

#[derive(BetterDefault)]
pub struct RetryTuple(#[default(5)] pub u32, pub bool);

#[derive(BetterDefault)]
pub enum Status {
    Done,
    #[default]
    Waiting {
        #[default(2)]
        seconds: u64,
    },
}

pub fn defaults() -> (Retry, RetryTuple, Status) {
    (Retry::default(), RetryTuple::default(), Status::default())
}
