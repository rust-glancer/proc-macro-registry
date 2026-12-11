use lunatic::ap::Config;
use lunatic::{AbstractProcess, ProcessName};

#[derive(ProcessName)]
#[lunatic(process_name = "witness.counter")]
pub struct Counter(u32);

#[lunatic::abstract_process(visibility = pub)]
impl Counter {
    #[init]
    fn start(_: Config<Self>, initial: u32) -> Result<Self, ()> {
        Ok(Self(initial))
    }

    #[handle_message]
    fn increase(&mut self, amount: u32) {
        self.0 += amount;
    }

    #[handle_request]
    fn read(&self) -> u32 {
        self.0
    }
}

mod entry {
    #[lunatic::main]
    fn main(mailbox: lunatic::Mailbox<()>) {
        let _ = mailbox;
    }
}

pub fn exercise(process: lunatic::ap::ProcessRef<Counter>) -> u32 {
    let _: <Counter as AbstractProcess>::Arg = 4;
    assert_eq!(Counter(0).process_name(), "witness.counter");
    process.increase(5);
    process.read()
}
