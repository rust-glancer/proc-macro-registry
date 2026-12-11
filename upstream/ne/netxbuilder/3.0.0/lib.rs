pub mod client {
    use anyhow::Result;
    use netxclient::prelude::*;

    #[build]
    pub trait Remote {
        #[tag(1000)]
        async fn ping(&self, value: u32) -> Result<u32>;
    }

    pub struct Local;

    #[build(Local)]
    pub trait LocalApi {
        #[tag(1001)]
        async fn ping(&self, value: u32) -> Result<u32>;
    }

    #[build_impl]
    impl LocalApi for Local {
        async fn ping(&self, value: u32) -> Result<u32> {
            Ok(value)
        }
    }
}

pub mod server {
    use anyhow::Result;
    use netxserver::prelude::*;

    #[build]
    pub trait Remote {
        #[tag(2000)]
        async fn ping(&self, value: u32) -> Result<u32>;
    }

    pub struct Local;

    #[build(Local)]
    pub trait LocalApi {
        #[tag(2001)]
        async fn ping(&self, value: u32) -> Result<u32>;
    }

    #[build_impl]
    impl LocalApi for Local {
        async fn ping(&self, value: u32) -> Result<u32> {
            Ok(value)
        }
    }
}
