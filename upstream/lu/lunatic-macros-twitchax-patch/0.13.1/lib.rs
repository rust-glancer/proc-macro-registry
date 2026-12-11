use lunatic::{ap::Config, Mailbox, ProcessName};

#[lunatic::main]
fn main(_: Mailbox<()>) {}

#[derive(ProcessName)]
#[lunatic(process_name = "counter-v2")]
pub struct Counter(u32);

#[lunatic::abstract_process]
impl Counter {
    #[init]
    fn create(_: Config<Self>, value: u32) -> Result<Self, ()> {
        Ok(Self(value))
    }
}
