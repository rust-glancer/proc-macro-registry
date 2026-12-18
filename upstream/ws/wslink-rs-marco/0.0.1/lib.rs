use wslink_rs::prelude::{
    Local2AsyncFn, ServerProtocol, WsLinkRpc, WsRsp, anyhow, rmp_serde, serde, wslink_rpc,
};

pub struct Service(u32);
impl ServerProtocol for Service {}

impl Service {
    #[wslink_rpc("calc.sum")]
    pub fn sum(&self, value: u32) -> anyhow::Result<u32> {
        Ok(self.0 + value)
    }

    #[wslink_rpc]
    fn reset(&mut self) -> u32 {
        self.0 = 0;
        self.0
    }

    pub fn rpcs() -> [WsLinkRpc; 2] {
        [Self::sum(), Self::reset()]
    }
}
