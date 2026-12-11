pub struct Counter;

#[ractor::actor(message = pub enum CounterMessage)]
impl Counter {
    #[ractor::message(Add(amount))]
    fn add(&self, amount: u32) {
        let _ = amount;
    }

    #[ractor::message(Remove(amount))]
    fn remove(&self, amount: u32) {
        let _ = amount;
    }
}

pub fn check() -> CounterMessage {
    CounterMessage::Add(17)
}
