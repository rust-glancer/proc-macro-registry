use jumo_derive::{Jumo, JumoItem};

#[derive(Jumo)]
#[jumo(kind = "struct", domain = "Business", id = "Business.Order")]
pub struct Order {
    #[jumo(unique)]
    pub code: u32,
}

pub fn order_identity() -> Option<&'static str> {
    Order::jumo_id()
}
