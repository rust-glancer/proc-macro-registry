#[derive(machinery::Singleton)]
pub struct Plugin;

#[machinery::export_singleton_fns]
impl Plugin {
    fn value(&self, input: u8) -> u8 {
        input
    }
}

pub struct Adapter;

#[machinery::export_instance_fns]
impl Adapter {
    fn wrapped(&self, input: u8) -> u8 {
        input
    }
}

pub const NAME: machinery::Identifier = machinery::identifier!("registry_witness");
