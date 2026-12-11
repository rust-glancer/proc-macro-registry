use alloy_consensus::{Signed, TransactionEnvelope, TxEip1559};

#[derive(Clone, Debug, TransactionEnvelope)]
#[envelope(tx_type_name = WireType, typed = TypedTransaction)]
pub enum Envelope {
    #[envelope(ty = 2)]
    Dynamic(Signed<TxEip1559>),
}

pub fn inspect(envelope: &Envelope, typed: TxEip1559) -> (WireType, TypedTransaction) {
    (envelope.tx_type(), TypedTransaction::Dynamic(typed))
}

pub fn decode_type(id: u8) -> Option<WireType> {
    WireType::try_from(id).ok()
}

pub fn wire_len(envelope: &Envelope) -> usize {
    alloy_consensus::private::alloy_eips::Encodable2718::encode_2718_len(envelope)
}
