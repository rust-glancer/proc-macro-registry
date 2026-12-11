use ibc::core::host::types::error::DecodingError;
use ibc::primitives::proto::{Any, Protobuf};
use ibc_testkit::testapp::ibc::clients::mock::client_state::MockClientState;
use ibc_testkit::testapp::ibc::clients::mock::consensus_state::MockConsensusState;
use ibc_testkit::testapp::ibc::core::types::DefaultIbcStore;

#[derive(Clone, Debug, ibc::derive::ClientState)]
#[validation(DefaultIbcStore)]
#[execution(DefaultIbcStore)]
pub enum IbcClient {
    Mock(MockClientState),
}

impl Protobuf<Any> for IbcClient {}

impl TryFrom<Any> for IbcClient {
    type Error = DecodingError;

    fn try_from(raw: Any) -> Result<Self, Self::Error> {
        MockClientState::try_from(raw).map(Self::Mock)
    }
}

impl From<IbcClient> for Any {
    fn from(client: IbcClient) -> Self {
        match client {
            IbcClient::Mock(state) => state.into(),
        }
    }
}

#[derive(Clone, Debug, ibc::derive::ConsensusState)]
pub enum IbcConsensus {
    Mock(MockConsensusState),
}

impl TryFrom<Any> for IbcConsensus {
    type Error = DecodingError;

    fn try_from(raw: Any) -> Result<Self, Self::Error> {
        MockConsensusState::try_from(raw).map(Self::Mock)
    }
}

impl From<IbcConsensus> for Any {
    fn from(consensus: IbcConsensus) -> Self {
        match consensus {
            IbcConsensus::Mock(state) => state.into(),
        }
    }
}

#[derive(Clone, Debug, ibc_core::derive::ClientState)]
#[validation(DefaultIbcStore)]
#[execution(DefaultIbcStore)]
pub enum CoreClient {
    Mock(MockClientState),
}

impl Protobuf<Any> for CoreClient {}

impl TryFrom<Any> for CoreClient {
    type Error = DecodingError;

    fn try_from(raw: Any) -> Result<Self, Self::Error> {
        MockClientState::try_from(raw).map(Self::Mock)
    }
}

impl From<CoreClient> for Any {
    fn from(client: CoreClient) -> Self {
        match client {
            CoreClient::Mock(state) => state.into(),
        }
    }
}

#[derive(Clone, Debug, ibc_core::derive::ConsensusState)]
pub enum CoreConsensus {
    Mock(MockConsensusState),
}

impl TryFrom<Any> for CoreConsensus {
    type Error = DecodingError;

    fn try_from(raw: Any) -> Result<Self, Self::Error> {
        MockConsensusState::try_from(raw).map(Self::Mock)
    }
}

impl From<CoreConsensus> for Any {
    fn from(consensus: CoreConsensus) -> Self {
        match consensus {
            CoreConsensus::Mock(state) => state.into(),
        }
    }
}
