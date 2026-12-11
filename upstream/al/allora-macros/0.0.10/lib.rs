#[derive(Debug)]
pub struct Clock;

#[allora::service(name = "clock")]
impl Clock {
    pub fn new() -> Clock {
        Clock
    }
}

#[async_trait::async_trait]
impl allora::Service for Clock {
    async fn process(&self, _: &mut allora::Exchange) -> allora::Result<()> {
        Ok(())
    }
}
