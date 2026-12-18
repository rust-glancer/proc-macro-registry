use atomr::macros::{props, Actor, Receive};
use atomr::prelude::{actor_msg, Context, Props};

#[actor_msg]
pub enum Message {
    Increment,
}

#[derive(Actor)]
#[msg(Message)]
pub struct Counter {
    pub count: u32,
}

impl Counter {
    async fn handle_msg(&mut self, _context: &mut Context<Self>, _message: Message) {
        self.count += 1;
    }
}

#[derive(Receive)]
#[msg(Message)]
#[receive(unit_variants(Increment))]
pub struct Router;

impl Router {
    async fn on_increment(&mut self, _context: &mut Context<Self>) {}
}

pub fn counter() -> Props<Counter> {
    props!(Counter { count: 0 })
}
