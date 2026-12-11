#[derive(serde::Serialize, magic_events::Event)]
#[event(type = "order.shipped", version = 2, subject = "orders.{id}")]
pub struct Shipped {
    pub id: u32,
}

#[derive(serde::Serialize, magic_events::Event)]
pub enum Orders {
    #[event(subject = "orders.{id}", type = "order.shipped", version = 2)]
    Shipped { id: u32 },
    #[event(type = "order.paid", version = 1, subject = "payments")]
    Paid(Shipped),
}
