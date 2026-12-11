use xactor::{message, Message};

#[message]
pub struct Shutdown;

pub struct Reply(pub u16);

#[message(result = "Reply")]
pub struct Query(pub u16);

pub fn reply(query: Query) -> <Query as Message>::Result {
    Reply(query.0)
}

pub mod entry {
    #[xactor::main]
    async fn main() -> Result<(), ()> {
        Ok(())
    }
}
