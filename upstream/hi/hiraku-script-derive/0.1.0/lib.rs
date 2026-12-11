use hiraku_script::{HksHandle, hks_define, hks_module};

#[derive(HksHandle)]
#[hks(handle_type = 1, name = "Device")]
pub struct DeviceId(u64);

pub struct DeviceContext;

#[hks_module("device")]
mod device {
    #[hks]
    fn ready(_ctx: &mut super::DeviceContext) -> bool {
        true
    }
}

hks_define! {
    pub enum Color { Black, White }
    impl Color {}
}
