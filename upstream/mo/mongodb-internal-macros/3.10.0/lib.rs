use mongodb_internal_macros::action_impl;

pub type BoxFuture<'a, T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + 'a>>;

mod action {
    pub trait Action: private::Sealed {}
    pub mod private {
        pub trait Sealed {}
    }
}

pub struct Find<'a> {
    pub row: &'a str,
}

#[action_impl]
impl<'a> Action for Find<'a> {
    type Future = FindFuture;

    async fn execute(self) -> &'a str {
        self.row
    }
}

pub fn find(value: Find<'_>) -> FindFuture<'_> {
    value.into_future()
}
